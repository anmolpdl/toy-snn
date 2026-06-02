use crate::core::{SnnCore, NeuralBuffer, SynapticBuffer, SnnConfig};

impl SnnCore {
    pub fn new(config: SnnConfig) -> Self {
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
