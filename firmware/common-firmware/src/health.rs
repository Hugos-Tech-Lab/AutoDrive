use std::ffi::CStr;
use std::fmt;

use esp_idf_sys::{
    MALLOC_CAP_8BIT, MALLOC_CAP_INTERNAL, TaskStatus_t, UBaseType_t, esp_get_free_heap_size,
    esp_get_minimum_free_heap_size, esp_timer_get_time, heap_caps_get_free_size,
    heap_caps_get_largest_free_block, uxTaskGetNumberOfTasks, uxTaskGetSystemState,
};

#[derive(Debug)]
pub struct TaskHealth {
    pub name: String,
    pub priority: u32,
    pub base_priority: u32,
    pub cpu_percent: u32,
    /// Minimum free stack space ever reached (in bytes)
    pub min_free_bytes: u32,
    /// Lowest memory address of this task's stack
    pub stack_base: usize,
}

#[derive(Debug)]
pub struct UnallocatedHeapMemory {
    pub total_free_kb: f32,
    pub min_ever_free_kb: f32,
    pub free_internal_kb: f32,
    pub max_new_stack: f32,
}

impl UnallocatedHeapMemory {
    pub fn analyze() -> Self {
        const BYTES_PER_KB: f32 = 1024.0;
        const INTERNAL_CAPS: u32 = MALLOC_CAP_INTERNAL | MALLOC_CAP_8BIT;

        unsafe {
            Self {
                total_free_kb: esp_get_free_heap_size() as f32 / BYTES_PER_KB,
                min_ever_free_kb: esp_get_minimum_free_heap_size() as f32 / BYTES_PER_KB,
                free_internal_kb: heap_caps_get_free_size(INTERNAL_CAPS) as f32 / BYTES_PER_KB,
                max_new_stack: heap_caps_get_largest_free_block(INTERNAL_CAPS) as f32
                    / BYTES_PER_KB,
            }
        }
    }
}

impl fmt::Display for UnallocatedHeapMemory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Total Free Heap:        {:.1} KB", self.total_free_kb)?;
        writeln!(f, "Min Free Heap Ever:     {:.1} KB", self.min_ever_free_kb)?;
        writeln!(f, "Free Internal RAM:      {:.1} KB", self.free_internal_kb)?;
        write!(f, "Max New Stack Block:    {:.1} KB", self.max_new_stack)
    }
}

#[derive(Debug)]
pub struct Health {
    pub uptime_ms: u64,
    pub task_health: Vec<TaskHealth>,
    pub unallocated_heap_memory: UnallocatedHeapMemory,
}

impl Health {
    pub fn analyze() -> Self {
        Self {
            uptime_ms: unsafe { esp_timer_get_time() as u64 / 1000 },
            task_health: Self::task_health(),
            unallocated_heap_memory: UnallocatedHeapMemory::analyze(),
        }
    }

    pub fn task_health() -> Vec<TaskHealth> {
        let num_tasks = unsafe { uxTaskGetNumberOfTasks() } as usize + 4;
        let mut task_array: Vec<TaskStatus_t> = Vec::with_capacity(num_tasks);
        let mut total_run_time: u32 = 0;

        let recorded_tasks = unsafe {
            let count = uxTaskGetSystemState(
                task_array.as_mut_ptr(),
                num_tasks as UBaseType_t,
                &mut total_run_time,
            );
            task_array.set_len(count as usize);
            count as usize
        };

        if recorded_tasks == 0 || total_run_time == 0 {
            return Vec::new();
        }

        let total_time_divisor = (total_run_time / 100).max(1);

        let mut tasks: Vec<TaskHealth> = task_array
            .iter()
            .map(|task| {
                let name = unsafe { CStr::from_ptr(task.pcTaskName) }
                    .to_str()
                    .unwrap_or("?")
                    .to_owned();

                TaskHealth {
                    name,
                    priority: task.uxCurrentPriority,
                    base_priority: task.uxBasePriority,
                    cpu_percent: task.ulRunTimeCounter / total_time_divisor,
                    min_free_bytes: task.usStackHighWaterMark,
                    stack_base: task.pxStackBase as usize,
                }
            })
            .collect();

        tasks.sort_by(|a, b| b.cpu_percent.cmp(&a.cpu_percent));
        tasks
    }
}

impl fmt::Display for Health {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "=== System Health (uptime: {} ms) ===", self.uptime_ms)?;
        writeln!(
            f,
            "{:<16} | {:>4} | {:>6} | {:>14} | {:>10}",
            "Task", "Prio", "CPU %", "Min Free Stack", "Stack Base"
        )?;
        writeln!(f, "{}", "-".repeat(63))?;

        for task in &self.task_health {
            let prio_str = if task.priority != task.base_priority {
                format!("{}({})", task.priority, task.base_priority)
            } else {
                format!("{}", task.priority)
            };

            writeln!(
                f,
                "{:<16} | {:>4} | {:>5}% | {:>10} B   | 0x{:08x}",
                task.name, prio_str, task.cpu_percent, task.min_free_bytes, task.stack_base
            )?;
        }

        writeln!(f, "{}", "-".repeat(63))?;
        write!(f, "{}", self.unallocated_heap_memory)
    }
}
