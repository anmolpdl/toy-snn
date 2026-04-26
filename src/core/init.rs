use crate::core::{SnnCore, NeuralBuffer, SynapticBuffer, SnnConfig};

impl SnnCore {
    pub fn new() -> Self {
        let config = SnnConfig {
            n_neurons: 100,
            connectivity: 3.,
            dt: 1.,

            v_rest: -70.0,
            lif_tau_m: 20.0,
            stdp_tau: 20.0,
            
            max_spike_delay: 1,
            
            spike_global_inhibition: 0.001, // how much each spike inhibits
            
            stdp_learning_rate: 0.02, // how fast to learn
            stdp_depression_factor: 0.01, // penalty for out-of-sync

            homeostasis_tau: 1000.,
            homeostasis_theta_base: -50.,
            homeostasis_theta_decay: 0.998,
            homeostasis_theta_step: 0.02,

            weight_decay_tau: 1000.,

            structural_sprout_chance: 0.2,
            
            synaptic_neuronal_budget: 30.0,
        };

        let neurons = NeuralBuffer {
            v_m: vec![-70.0; config.n_neurons],
            theta: vec![-50.0; config.n_neurons], // default threshold
            trace_pre: vec![0.0; config.n_neurons],
            trace_post: vec![0.0; config.n_neurons],
            spikes: vec![0; config.n_neurons],

            spike_queue: vec![vec![0.; config.max_spike_delay]; config.n_neurons],
        };

        let mut weights = Vec::new();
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
                    weights.push(rand::random::<f32>() * 2.5 + 0.5);
                    targets.push(j);

                    delays.push((rand::random::<f32>() * 14.0 + 1.0) as u32); // random delay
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
