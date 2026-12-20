use std::{sync::Arc, time::Duration};

use anyhow::bail;
use auto_drive_edge_protocol::{
    auto_drive_edge_service::v1::{
        CancelAutoScriptRequest, CloneAutoScriptRequest, EnqueueAutoScriptRequest,
        InspectAutoScriptSourceRequest, WatchAutoScriptsRequest, WatchAutoScriptsResponse,
        auto_drive_edge_service_client::AutoDriveEdgeServiceClient,
    },
    auto_script_metadata::AutoScriptMetadata,
};
use futures_util::Stream;
use log::{info, warn};
use tokio::{
    sync::watch,
    task::JoinHandle,
    time::{sleep, timeout},
};
use tokio_stream::wrappers::WatchStream;
use tonic::{Status, Streaming, transport::Channel};

use crate::edge_client::{auto_script::AutoScript, grpc_connect::grpc_connect};

#[derive(Debug, Clone)]
pub struct AutoScripts {
    auto_scripts: watch::Receiver<Vec<AutoScript>>,
    _watch_auto_scripts_task: Arc<JoinHandle<()>>,
    client: AutoDriveEdgeServiceClient<Channel>,
}

impl AutoScripts {
    pub fn new(client: AutoDriveEdgeServiceClient<Channel>) -> Self {
        let (auto_scripts_tx, auto_scripts) = watch::channel::<Vec<AutoScript>>(vec![]);

        let watch_auto_scripts_task =
            tokio::spawn(watch_auto_scripts(client.clone(), auto_scripts_tx));

        Self {
            auto_scripts,
            _watch_auto_scripts_task: Arc::new(watch_auto_scripts_task),
            client,
        }
    }

    pub async fn inspect_auto_script_source(&self, run_uuid: String) -> anyhow::Result<String> {
        let response = self
            .client
            .clone()
            .inspect_auto_script_source(InspectAutoScriptSourceRequest {
                existing_run_uuid: run_uuid,
            })
            .await?;

        let wasm_bytes = response.get_ref().uploaded_auto_script.clone();

        let human_readable_string = wasmprinter::print_bytes(wasm_bytes)?;
        Ok(human_readable_string)
    }

    pub async fn clone_auto_script(&self, existing_run_uuid: String) -> anyhow::Result<String> {
        let response = self
            .client
            .clone()
            .clone_auto_script(CloneAutoScriptRequest { existing_run_uuid })
            .await;

        let response = match response {
            Ok(response) => response,
            Err(err) => bail!("edge clone request failed with status ({err})"),
        };

        Ok(response.into_inner().run_uuid)
    }

    pub async fn cancel(&self, run_uuid: String) -> anyhow::Result<()> {
        let valid_run_uuid;
        {
            let auto_scripts = self.auto_scripts.borrow();

            let script = auto_scripts
                .iter()
                .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

            valid_run_uuid = script.is_some();
        }

        if !valid_run_uuid {
            bail!("script with UUID ({run_uuid}) not found");
        }

        let response = self
            .client
            .clone()
            .cancel_auto_script(CancelAutoScriptRequest { run_uuid })
            .await; // TODO check response 

        let _response = match response {
            Ok(response) => response,
            Err(err) => bail!("edge cancel request failed with status ({err})"),
        };

        Ok(())
    }

    /// Username of whoever queued run `run_uuid`, if the edge knows the run.
    pub fn owner_of(&self, run_uuid: &str) -> Option<String> {
        self.auto_scripts
            .borrow()
            .iter()
            .find(|auto_script| auto_script.metadata.run_uuid == run_uuid)
            .map(|auto_script| auto_script.metadata.owner_name.clone())
    }

    pub fn stream(&self) -> impl Stream<Item = Vec<AutoScript>> + Send + Sync + 'static {
        WatchStream::new(self.auto_scripts.clone())
    }

    pub async fn find_auto_script(
        &self,
        run_uuid: String,
        timeout_duration: Duration,
    ) -> anyhow::Result<AutoScript> {
        let mut auto_scripts = self.auto_scripts.clone();

        let auto_scripts = timeout(
            timeout_duration,
            auto_scripts.wait_for(|auto_scripts| {
                auto_scripts
                    .iter()
                    .find(|auto_script| auto_script.metadata.run_uuid == run_uuid)
                    .is_some()
            }),
        )
        .await;

        let auto_scripts = match auto_scripts {
            Ok(auto_scripts) => auto_scripts,
            Err(_err) => bail!(format!(
                "timeout while waiting for auto script ({run_uuid})"
            )),
        };

        let auto_scripts = match auto_scripts {
            Ok(auto_scripts) => auto_scripts,
            Err(err) => bail!(format!("error ({err}) while waiting for script")),
        };

        let auto_script = auto_scripts
            .iter()
            .find(|auto_script| auto_script.metadata.run_uuid == run_uuid);

        let auto_script = match auto_script {
            Some(auto_script) => auto_script,
            None => {
                bail!("waited for script, apparently found but now I'm lost (programmer bug here!)")
            }
        };

        Ok(auto_script.clone())
    }

    pub async fn enqueue(
        &self,
        owner_name: String,
        owner_comment: String,
        data: Vec<u8>,
        script_type: i32,
    ) -> anyhow::Result<String> {
        let response = self
            .client
            .clone()
            .enqueue_auto_script(EnqueueAutoScriptRequest {
                owner_name,
                owner_comment,
                data,
                script_type,
            })
            .await
            .unwrap();

        Ok(response.into_inner().run_uuid)
    }
}

async fn watch_auto_scripts(
    client: AutoDriveEdgeServiceClient<Channel>,
    tracked_auto_scripts: watch::Sender<Vec<AutoScript>>,
) {
    loop {
        if tracked_auto_scripts.is_closed() {
            info!("no longer watching auto scripts (receiver dropped)");
            return;
        }

        let stream = grpc_connect(
            client.clone(),
            WatchAutoScriptsRequest {},
            AutoDriveEdgeServiceClient::watch_auto_scripts,
        )
        .await;

        match process_auto_scripts_stream(stream, &client, &tracked_auto_scripts).await {
            Ok(()) => warn!("auto scripts stream ended by edge; reconnecting..."),
            Err(err) => warn!("error from the edge: {err}; reconnecting..."),
        }

        sleep(Duration::from_secs(1)).await;
    }
}

async fn process_auto_scripts_stream(
    mut stream: Streaming<WatchAutoScriptsResponse>,
    client: &AutoDriveEdgeServiceClient<Channel>,
    tracked_auto_scripts: &watch::Sender<Vec<AutoScript>>,
) -> Result<(), Status> {
    while let Some(response) = stream.message().await? {
        tracked_auto_scripts.send_modify(|tracked_auto_scripts| {
            let updated_tracked_auto_scripts = response
                .scripts
                .into_iter()
                .filter_map(|incoming| match AutoScriptMetadata::try_from(incoming) {
                    Ok(meta) => Some(meta),
                    Err(_) => {
                        warn!("Invalid AutoScriptMetadata from edge");
                        None
                    }
                })
                .map(|incoming_script_metadata| {
                    if let Some(pos) = tracked_auto_scripts.iter().position(|existing| {
                        existing.metadata.run_uuid == incoming_script_metadata.run_uuid
                    }) {
                        let mut script = tracked_auto_scripts.swap_remove(pos);
                        script.metadata = incoming_script_metadata;
                        script
                    } else {
                        AutoScript::new(client.clone(), incoming_script_metadata)
                    }
                })
                .collect();

            *tracked_auto_scripts = updated_tracked_auto_scripts;
        });
    }

    Ok(())
}
