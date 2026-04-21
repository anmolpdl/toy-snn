pub mod engine;
pub mod init;

pub struct NeuralBuffer {
    pub v_m: Vec<f32>,
    pub theta: Vec<f32>,
    pub trace_pre: Vec<f32>,
    pub trace_post: Vec<f32>,
    pub spikes: Vec<bool>,
}

pub struct SynapticBuffer {
    pub weights: Vec<f32>,
    pub targets: Vec<usize>,
    pub row_offsets: Vec<usize>,
}


pub struct SnnConfig {
    pub size: usize,
    pub dt: f32,
    pub tau_m: f32,
    pub v_rest: f32,
}

pub struct SnnCore {
    pub neurons: NeuralBuffer,
    pub synapses: SynapticBuffer,
    pub config: SnnConfig,
}
