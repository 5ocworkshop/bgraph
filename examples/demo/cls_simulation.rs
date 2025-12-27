// <FILE>examples/demo/cls_simulation.rs</FILE> - <DESC>Demo simulation state management</DESC>
// <VERS>VERSION: 1.9.0</VERS>
// <WCTX>bgraph: btop-style widgets</WCTX>
// <CLOG>Add scratch buffer to avoid per-frame sparkline allocations</CLOG>

//! Simulation state for the bgraph demo.
//!
//! Manages CPU, network, and memory time series data with realistic patterns.

use bgraph::{DualTimeSeriesState, MiniTimeSeriesState, MultiTimeSeriesState, TimeSeriesState};

use super::fnc_random_range::random_range;

/// Disk usage info for btop panel.
pub struct DiskInfo {
    pub name: String,
    pub total_gb: f32,
    pub used_gb: f32,
}

impl DiskInfo {
    pub fn free_gb(&self) -> f32 {
        self.total_gb - self.used_gb
    }
    pub fn used_pct(&self) -> u8 {
        ((self.used_gb / self.total_gb) * 100.0) as u8
    }
    pub fn free_pct(&self) -> u8 {
        ((self.free_gb() / self.total_gb) * 100.0) as u8
    }
}

/// Holds all simulation state for the demo.
pub struct Simulation {
    pub cpu: MultiTimeSeriesState,
    pub cpu_cores: [TimeSeriesState; 4],
    pub cpu_values: [f32; 4],

    pub network: DualTimeSeriesState,
    pub rx_series: TimeSeriesState,
    pub tx_series: TimeSeriesState,
    pub rx_value: f32,
    pub tx_value: f32,

    pub memory: TimeSeriesState,
    pub mem_value: f32,

    // btop panel state
    pub btop_cores: Vec<MiniTimeSeriesState>,
    pub btop_spark_scratch: Vec<f32>,
    pub btop_mem_used: TimeSeriesState,
    pub btop_mem_available: TimeSeriesState,
    pub btop_mem_cached: TimeSeriesState,
    pub btop_mem_free: TimeSeriesState,
    pub btop_mem_values: BtopMemValues,
    pub btop_disks: Vec<DiskInfo>,
    pub btop_scroll: u16,

    pub tick: u64,
}

/// Memory values for btop panel display.
pub struct BtopMemValues {
    pub total_gb: f32,
    pub used_gb: f32,
    pub available_gb: f32,
    pub cached_gb: f32,
    pub free_gb: f32,
    pub swap_total_gb: f32,
    pub swap_used_gb: f32,
}

impl BtopMemValues {
    pub fn pct(&self, val: f32) -> u8 {
        ((val / self.total_gb) * 100.0) as u8
    }
    pub fn swap_pct(&self) -> u8 {
        ((self.swap_used_gb / self.swap_total_gb) * 100.0) as u8
    }
    pub fn swap_free_pct(&self) -> u8 {
        (((self.swap_total_gb - self.swap_used_gb) / self.swap_total_gb) * 100.0) as u8
    }
}

impl Simulation {
    /// Create a new simulation with the given buffer capacity.
    pub fn new(capacity: usize) -> Self {
        let mut cpu = MultiTimeSeriesState::with_range(4, capacity, 0.0, 100.0);
        cpu.set_label(0, "Core 0".to_string());
        cpu.set_label(1, "Core 1".to_string());
        cpu.set_label(2, "Core 2".to_string());
        cpu.set_label(3, "Core 3".to_string());

        // btop panel: 20 CPU cores with sparklines (capacity 50 matches original demo_btop)
        let btop_cores: Vec<MiniTimeSeriesState> = (0..20)
            .map(|_| MiniTimeSeriesState::with_range(50, 0.0, 100.0))
            .collect();

        let btop_spark_scratch = Vec::with_capacity(btop_cores.first().map_or(0, |s| s.capacity()));

        Self {
            cpu,
            cpu_cores: [
                TimeSeriesState::with_range(capacity, 0.0, 100.0),
                TimeSeriesState::with_range(capacity, 0.0, 100.0),
                TimeSeriesState::with_range(capacity, 0.0, 100.0),
                TimeSeriesState::with_range(capacity, 0.0, 100.0),
            ],
            cpu_values: [25.0, 45.0, 35.0, 55.0],
            network: DualTimeSeriesState::with_ranges(capacity, (0.0, 100.0), (0.0, 100.0)),
            rx_series: TimeSeriesState::with_range(capacity, 0.0, 100.0),
            tx_series: TimeSeriesState::with_range(capacity, 0.0, 100.0),
            rx_value: 30.0,
            tx_value: 15.0,
            memory: TimeSeriesState::with_range(capacity, 0.0, 100.0),
            mem_value: 42.0,
            btop_cores,
            btop_spark_scratch,
            // btop memory: capacity 30 matches original demo_btop narrower graphs
            btop_mem_used: TimeSeriesState::with_range(30, 0.0, 100.0),
            btop_mem_available: TimeSeriesState::with_range(30, 0.0, 100.0),
            btop_mem_cached: TimeSeriesState::with_range(30, 0.0, 100.0),
            btop_mem_free: TimeSeriesState::with_range(30, 0.0, 100.0),
            btop_mem_values: BtopMemValues {
                total_gb: 32.0,
                used_gb: 18.0,
                available_gb: 10.0,
                cached_gb: 6.0,
                free_gb: 8.0,
                swap_total_gb: 8.0,
                swap_used_gb: 1.2,
            },
            btop_disks: vec![
                DiskInfo {
                    name: "/".into(),
                    total_gb: 120.0,
                    used_gb: 54.0,
                },
                DiskInfo {
                    name: "/home".into(),
                    total_gb: 500.0,
                    used_gb: 360.0,
                },
            ],
            btop_scroll: 0,
            tick: 0,
        }
    }

    /// Advance simulation by one tick (non-btop panels).
    pub fn update(&mut self) {
        self.tick += 1;
        self.update_cpu();
        self.update_network();
        self.update_memory();
    }

    /// Advance btop simulation (call at 300ms intervals).
    pub fn update_btop_panel(&mut self) {
        self.update_btop();
    }

    fn update_cpu(&mut self) {
        for i in 0..4 {
            let spike = if self.tick % (80 + i as u64 * 25) == 0 {
                random_range(25.0, 45.0)
            } else {
                0.0
            };
            let jitter = random_range(-2.0, 2.0);
            let decay = (45.0 + (i as f32 * 8.0) - self.cpu_values[i]) * 0.008;

            self.cpu_values[i] = (self.cpu_values[i] + jitter + decay + spike).clamp(8.0, 95.0);
            self.cpu.push(i, self.cpu_values[i]);
            self.cpu_cores[i].push(self.cpu_values[i]);
        }
    }

    fn update_network(&mut self) {
        // RX: faster oscillation with occasional spikes
        let rx_wave = (self.tick as f32 * 0.12).sin() * 25.0;
        let rx_spike = if self.tick % 60 == 0 {
            random_range(25.0, 45.0)
        } else {
            0.0
        };
        let rx_jitter = random_range(-5.0, 5.0);
        let rx_decay = (50.0 - self.rx_value) * 0.04;
        self.rx_value =
            (self.rx_value + rx_jitter + rx_decay + rx_spike + rx_wave * 0.15).clamp(8.0, 95.0);

        // TX: slower oscillation with different phase
        let tx_wave = (self.tick as f32 * 0.07 + 2.5).sin() * 20.0;
        let tx_spike = if self.tick % 90 == 0 {
            random_range(20.0, 40.0)
        } else {
            0.0
        };
        let tx_jitter = random_range(-4.0, 4.0);
        let tx_decay = (45.0 - self.tx_value) * 0.035;
        self.tx_value =
            (self.tx_value + tx_jitter + tx_decay + tx_spike + tx_wave * 0.12).clamp(8.0, 92.0);

        self.network.push(self.rx_value, self.tx_value);
        self.rx_series.push(self.rx_value);
        self.tx_series.push(self.tx_value);
    }

    fn update_memory(&mut self) {
        let alloc = if self.tick % 300 == 0 {
            random_range(10.0, 18.0)
        } else if self.tick % 500 == 0 {
            random_range(-15.0, -8.0)
        } else {
            0.0
        };
        let mem_decay = (45.0 - self.mem_value) * 0.003;
        self.mem_value =
            (self.mem_value + random_range(-0.2, 0.3) + mem_decay + alloc).clamp(25.0, 85.0);
        self.memory.push(self.mem_value);
    }

    fn update_btop(&mut self) {
        // Update 20 btop CPU cores
        // Cores 0-8 feed the gauges - give them higher values to show range
        for (i, core) in self.btop_cores.iter_mut().enumerate() {
            let (base, spike_chance) = if i < 9 {
                // Gauge cores: higher bases, more frequent spikes
                let b = 30.0 + ((i % 5) as f32 * 15.0); // 30, 45, 60, 75, 90, 30, 45, 60, 75
                (b, 0.70) // 30% spike chance
            } else {
                // Sparkline-only cores: normal behavior
                let b = 10.0 + ((i % 5) as f32 * 12.0);
                (b, 0.88) // 12% spike chance
            };
            let noise = (random_range(0.0, 1.0) - 0.5) * 25.0;
            let spike = if random_range(0.0, 1.0) > spike_chance {
                50.0 + random_range(0.0, 1.0) * 30.0
            } else {
                0.0
            };
            core.push((base + noise + spike).clamp(0.0, 98.0));
        }

        // Update btop memory - wider swings to show gradients
        let m = &mut self.btop_mem_values;
        m.used_gb += (random_range(0.0, 1.0) - 0.48) * 1.5;
        m.cached_gb += (random_range(0.0, 1.0) - 0.5) * 0.8;
        m.used_gb = m.used_gb.clamp(4.0, 30.0);
        m.cached_gb = m.cached_gb.clamp(1.0, 15.0);
        m.free_gb = (m.total_gb - m.used_gb - m.cached_gb).max(1.0);
        m.available_gb = m.free_gb + m.cached_gb * 0.8;

        self.btop_mem_used.push(m.used_gb / m.total_gb * 100.0);
        self.btop_mem_available
            .push(m.available_gb / m.total_gb * 100.0);
        self.btop_mem_cached.push(m.cached_gb / m.total_gb * 100.0);
        self.btop_mem_free.push(m.free_gb / m.total_gb * 100.0);

        // Swap occasionally changes
        if random_range(0.0, 1.0) > 0.9 {
            m.swap_used_gb += (random_range(0.0, 1.0) - 0.5) * 0.1;
            m.swap_used_gb = m.swap_used_gb.clamp(0.0, 4.0);
        }

        // Disk usage occasionally changes
        for disk in &mut self.btop_disks {
            if random_range(0.0, 1.0) > 0.85 {
                let delta = (random_range(0.0, 1.0) - 0.5) * 0.5;
                disk.used_gb = (disk.used_gb + delta).clamp(1.0, disk.total_gb - 1.0);
            }
        }
    }
}

// <FILE>examples/demo/cls_simulation.rs</FILE> - <DESC>Demo simulation state management</DESC>
// <VERS>END OF VERSION: 1.8.0</VERS>
