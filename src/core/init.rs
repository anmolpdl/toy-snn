use crate::core::{SnnCore, NeuralBuffer, SynapticBuffer, SnnConfig};

impl SnnCore {
    pub fn new(size: usize, conn_density: f32) -> Self {
        let dt = 0.001;
        let max_delay = 16;

        let neurons = NeuralBuffer {
            v_m: vec![-70.0; size],
            theta: vec![-50.0; size], // default threshold
            trace_pre: vec![0.0; size],
            trace_post: vec![0.0; size],
            spikes: vec![0; size],

            spike_queue: vec![vec![0.; max_delay]; size],
        };

        let mut weights = Vec::new();
        let mut targets = Vec::new();
        let mut row_offsets = vec![0; size+1];
        let mut delays = Vec::new();
        //
        // Replacement manual wiring
        let mut count = 0;
        for i in 0..size {
            for j in 0..size {
                if i == j { continue; } // no self talk

                if rand::random::<f32>() < conn_density {
                    weights.push(rand::random::<f32>() * 2.5 + 0.5);
                    targets.push(j);

                    delays.push((rand::random::<f32>() * 14.0 + 1.0) as u32); // random delay
                    count += 1;
                }
            }
            row_offsets[i+1] = count;
        }
        // Replacement ends

        // println!("ROW offsets after new:: {:?}", row_offsets);
        // let mut current_offset = 0;
        // for i in 0..size {
        //     for j in 0..size {
        //         if i == j { continue; } // for self loops

        //         if rand::random::<f32>() < conn_density {
        //             weights.push(rand::random::<f32>() * 2.0);
        //             targets.push(j);
        //             current_offset += 1;
        //         }
        //     }
        //     row_offsets[i+1] = current_offset;
        // }

        let synapses = SynapticBuffer {
            weights,
            targets,
            row_offsets,
            delays
        };

        let config = SnnConfig {
            size,
            dt,
            tau_m: 20.0,
            v_rest: -70.0,
            tau_stdp: 20.0,
            neuronal_budget: 20.0,
        };

        Self {
            neurons,
            synapses,
            config,
        }

    }
}
