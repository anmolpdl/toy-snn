use arc_swap::ArcSwap;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Default)]
pub struct SnnSnapshot {
    pub dt: f32,
    pub n_neurons: usize,

    pub v_m: Vec<f32>,
    pub spiking: Vec<bool>,
    pub theta: Vec<f32>,
    pub weights: Vec<f32>,
    pub targets: Vec<usize>,
    pub row_offsets: Vec<usize>,
    pub i_ext: Vec<f32>,

    pub sys_metrics: HashMap<String, f32>,
}

pub struct SharedState {
    inner: ArcSwap<SnnSnapshot>,
}

impl SharedState {
    pub fn new() -> Self {
        let initial = Arc::new(SnnSnapshot {
                n_neurons: 0,
                dt: 1.,
                v_m: Vec::new(),
                spiking: Vec::new(),
                theta: Vec::new(),
                weights: Vec::new(),
                targets: Vec::new(),
                row_offsets: Vec::new(),
                i_ext: Vec::new(),

                sys_metrics: HashMap::new(),
            });
        Self {
            inner: ArcSwap::from(initial),
        }
    }

    // call this to publish latest values
    pub fn publish_snapshot(&self, dt: f32, n_neurons: usize, v_m: &[f32], spiking: &[bool], theta: &[f32], weights: &[f32], targets: &[usize], row_offsets: &[usize], i_ext: &[f32], sys_metrics: &HashMap<String, f32>) {
        self.inner.store(Arc::new(SnnSnapshot {
            dt: dt,
            n_neurons: n_neurons,
            v_m: v_m.to_vec(), 
            spiking: spiking.to_vec(), 
            theta: theta.to_vec(),
            weights: weights.to_vec(),
            targets: targets.to_vec(),
            row_offsets: row_offsets.to_vec(),
            i_ext: i_ext.to_vec(),

            sys_metrics: sys_metrics.clone(),
        }));
    }

    // any observer can call this to get a copy
    pub fn get_snapshot(&self) -> Arc<SnnSnapshot> {
        self.inner.load_full()
    }
}
