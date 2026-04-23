pub mod engine;
pub mod init;

// Neural components
pub struct NeuralBuffer {
    pub v_m: Vec<f32>,
    pub theta: Vec<f32>,
    pub trace_pre: Vec<f32>,
    pub trace_post: Vec<f32>,
    pub spikes: Vec<u32>,

    // for mailbox
    pub spike_queue: Vec<Vec<f32>>,
}

// Synaptic components
pub struct SynapticBuffer {
    pub weights: Vec<f32>,
    pub targets: Vec<usize>,
    pub row_offsets: Vec<usize>,
    pub delays: Vec<u32>,
}

// Config components
pub struct SnnConfig {
    pub size: usize,
    pub dt: f32,
    pub tau_m: f32,
    pub v_rest: f32,
    pub tau_stdp: f32,
    pub neuronal_budget: f32,
}

// Main world entity
pub struct SnnCore {
    pub neurons: NeuralBuffer,
    pub synapses: SynapticBuffer,
    pub config: SnnConfig,
}
