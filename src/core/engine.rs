use crate::core::{NeuralBuffer, SynapticBuffer, SnnConfig};

pub struct SnnSystems;

impl SnnSystems {
    // System 1: Leaky Integrate and Fire
    pub fn integrate(n: &mut NeuralBuffer, c: &SnnConfig, i_ext: &[f32]) {
        let trace_decay = 0.9;

        for i in 0..c.size {
            n.v_m[i] += (-(n.v_m[i] - c.v_rest) + i_ext[i]) * (c.dt / c.tau_m);

            // decay traces
            n.trace_pre[i] *= trace_decay;
            n.trace_post[i] *= trace_decay;
        }
    }

    // System 2: Spikes and Propagation
    pub fn spike(n: &mut NeuralBuffer, s: &SynapticBuffer, c: &SnnConfig) {
        for i in 0..c.size {
            if n.v_m[i] >= n.theta[i] {
                //triggered
            //println!("Neuron {}:: DEBUG inside system_spike, voltage: {}, threshold: {}, row_offsets: {:?}", i, n.v_m[i], n.theta[i], s.row_offsets);

                n.spikes[i] = true;
                n.v_m[i] = c.v_rest;
                n.trace_pre[i] += 1.0;

                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];

                for idx in start..end {
                    let target = s.targets[idx];
                    n.v_m[target] += s.weights[idx];
                    //println!("SPIKE! Neuron {} fired. Connection range: {} to {}", i, start, end);

                    n.trace_post[target] += 0.5;
                }

            } else {
                n.spikes[i] = false;
            }
        }
    }

    // System 3: STDP (Plasticity)
    pub fn stdp(n: &mut NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        let learning_rate = 0.05;
        let depression_factor = 0.1; // penalty for out-of-sync

        for i in 0..c.size {
            if n.spikes[i] {
                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];

                for idx in start..end {
                    let target = s.targets[idx];

                    let delta_w = (n.trace_post[target] - depression_factor) * learning_rate;
                    s.weights[idx] = (s.weights[idx] + delta_w).clamp(0.0, 5.0);
                }
            }
        }
    }

    // System 4: Homeostasis
    pub fn homeostasis(n: &mut NeuralBuffer, c: &SnnConfig) {
        let theta_decay = 0.995;
        let theta_base = -50.0;
        let theta_step = 0.15;

        for i in 0..c.size {
            n.theta[i] = theta_base + (n.theta[i] - theta_base) * theta_decay;
            if n.spikes[i] {
                n.theta[i] += theta_step;
            }

        }
        
    }
}
