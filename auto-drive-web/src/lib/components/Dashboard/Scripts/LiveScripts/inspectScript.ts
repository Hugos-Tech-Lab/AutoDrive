// LiveScripts/inspectScript.ts
import { endpointRoot } from "../../../../../endpoint";

export async function inspectScript(
  run_uuid: string | undefined,
): Promise<void> {
  if (!run_uuid) return;

  try {
    const response = await fetch(`${endpointRoot()}/autoscript/inspect`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({ run_uuid }),
    });

    if (!response.ok) {
      throw new Error(`HTTP ${response.status}: ${response.statusText}`);
    }

    const content = await response.text();

    // Create a blob and trigger a download named after the run_uuid
    const blob = new Blob([content], { type: "text/plain;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = `${run_uuid}.txt`;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  } catch (error) {
    console.error("Failed to inspect script:", error);
  }
}
