use crate::core::{SnnCore, NeuralBuffer, SynapticBuffer, SnnConfig};

impl SnnCore {
    pub fn new() -> Self {
        let config = SnnConfig {
            n_neurons: 20,
            connectivity: 3.,
            dt: 1.,

            w_max: 1.,

            v_rest: 0.,
            lif_tau_m: 8.0,
            stdp_tau: 24.0,
            
            max_spike_delay: 16,
            
            spike_global_inhibition: 0.005, // how much each spike inhibits
            
            stdp_learning_rate: 0.02, // how fast to learn
            stdp_depression_factor: 0.0001, // penalty for out-of-sync

            homeostasis_tau: 500.,
            homeostasis_theta_base: 1.,
            homeostasis_theta_step: 0.01,

            weight_decay_tau: 25000.,
            
            poisson_noise_intensity: 1.,
            poisson_noise_density: 0.01,



            // other systems
            structural_sprout_chance: 0.1,
            
            synaptic_neuronal_budget: 25.0,
            metabolic_scaling_tau: 2000.,
            metabolic_scaling_poisson: 0.1,

        };

        let neurons = NeuralBuffer {
            v_m: vec![config.v_rest; config.n_neurons],
            theta: vec![config.homeostasis_theta_base; config.n_neurons], // default threshold
            trace_pre: vec![0.; config.n_neurons],
            trace_post: vec![0.; config.n_neurons],
            spiking: vec![false; config.n_neurons],

            // circular buffer
            spike_queue: vec![0.; config.max_spike_delay * config.n_neurons],
            queue_ptr: 0,
        };

        let mut weights = Vec::with_capacity(config.n_neurons * config.connectivity as usize);
        let mut targets = Vec::new();
        let mut row_offsets = vec![0; config.n_neurons+1];
        let mut delays = Vec::new();
        //
        // Replacement manual wiring
        let mut count = 0;
        for i in 0..config.n_neurons {
            for j in 0..config.n_neurons {
                if i == j { continue; } // no self talk

                if rand::random::<f32>() < (config.connectivity / config.n_neurons as f32) {
                    weights.push(rand::random::<f32>() * config.w_max * 0.7);
                    targets.push(j);

                    delays.push((rand::random::<f32>() * config.max_spike_delay as f32) as u32); // random delay
                    count += 1;
                }
            }
            row_offsets[i+1] = count;
        }
        // Replacement ends

        let synapses = SynapticBuffer {
            weights,
            targets,
            row_offsets,
            delays
        };
        

        Self {
            neurons,
            synapses,
            config,
        }
    }
}
