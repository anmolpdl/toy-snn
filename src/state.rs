use arc_swap::ArcSwap;
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct SnnSnapshot {
    pub v_m: Vec<f32>,
    pub spikes: Vec<u32>,
    pub theta: Vec<f32>,
    pub weights: Vec<f32>,
    pub targets: Vec<usize>,
    pub row_offsets: Vec<usize>,
    pub size: usize,
}

pub struct SharedState {
    inner: ArcSwap<SnnSnapshot>,
}

impl SharedState {
    pub fn new() -> Self {
        let initial = Arc::new(SnnSnapshot {
                v_m: Vec::new(),
                spikes: Vec::new(),
                theta: Vec::new(),
                weights: Vec::new(),
                targets: Vec::new(),
                row_offsets: Vec::new(),
                size: 0
            });
        Self {
            inner: ArcSwap::from(initial),
        }
    }

    // call this to publish latest values
    pub fn publish_snapshot(&self, v_m: &[f32], spikes: &[u32], theta: &[f32], weights: &[f32], targets: &[usize], row_offsets: &[usize]) {
        let size = v_m.len();
        self.inner.store(Arc::new(SnnSnapshot {
            v_m: v_m.to_vec(), 
            spikes: spikes.to_vec(), 
            theta: theta.to_vec(),
            weights: weights.to_vec(),
            targets: targets.to_vec(),
            row_offsets: row_offsets.to_vec(),
            size
        }));
    }

    // any observer can call this to get a copy
    pub fn get_snapshot(&self) -> Arc<SnnSnapshot> {
        self.inner.load_full()
    }

    pub fn request_resize(&self, new_size: usize) {
        // We publish empty snapshot with new size
        // consumers should re-alloc when this happens
        self.inner.store(Arc::new(SnnSnapshot {
            size: new_size,
            ..Default::default()
         }))
    }
}
