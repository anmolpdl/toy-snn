pub mod engine;
pub mod init;

// Neural components
pub struct NeuralBuffer {
    pub v_m: Vec<f32>,
    pub theta: Vec<f32>,
    pub trace_pre: Vec<f32>,
    pub trace_post: Vec<f32>,
    pub spiking: Vec<bool>,

    // for mailbox
    pub spike_queue: Vec<f32>,
    pub queue_ptr: usize,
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
    pub n_neurons: usize,
    pub connectivity: f32,

    pub w_max: f32,
    pub dt: f32,
    
    pub v_rest: f32,
    
    pub max_spike_delay: usize,

    // LIF system
    pub lif_tau_m: f32,
    pub stdp_tau: f32,
    pub spike_global_inhibition: f32,
    

    // STDP system
    pub stdp_learning_rate: f32,
    pub stdp_depression_factor: f32,

    // Threshold homeostasis system
    pub homeostasis_tau: f32,
    pub homeostasis_theta_base: f32,
    pub homeostasis_theta_step: f32,

    // Weight decay system
    pub weight_decay_tau: f32,

    // Structural plasticity system
    pub structural_sprout_chance: f32,
    
    // Synaptic scaling system
    pub synaptic_neuronal_budget: f32,
    pub metabolic_scaling_tau: f32,
    pub metabolic_scaling_poisson: f32,
    
    // Basal noise system
    pub poisson_noise_intensity: f32,
    pub poisson_noise_density: f32,

}

// Main world entity
pub struct SnnCore {
    pub neurons: NeuralBuffer,
    pub synapses: SynapticBuffer,
    pub config: SnnConfig,
}
