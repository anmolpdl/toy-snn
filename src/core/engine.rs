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

                n.spikes[i] += 1;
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

            }
        }
    }

    // System 3: STDP (Plasticity)
    pub fn stdp(n: &mut NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        let learning_rate = 0.6;
        let depression_factor = 0.05; // penalty for out-of-sync

        for i in 0..c.size {
            if n.spikes[i] > 0 {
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
            if n.spikes[i] > 0 {
                n.theta[i] += theta_step;
            }
        }
    }

    // System 5: Weight decay
    pub fn weight_decay(synapses: &mut SynapticBuffer) {
        let decay_rate = 0.999;
        for w in synapses.weights.iter_mut() {
            *w *= decay_rate;

            if *w < 0.001 { *w = 0.; }
        }
    }

    // System 6: Structural plasticity - birth synapses occasionally
    pub fn structural_plasticity(n: &NeuralBuffer, s: &mut SynapticBuffer) {
        let sprout_chance = 0.05;

        for i in 0..n.v_m.len() {
            // only sprout from spiking neurons
            if n.spikes[i] > 0 && rand::random::<f32>() < sprout_chance {
                // pick random potential neighbor
                let target = (rand::random::<f32>() * (n.v_m.len() as f32)) as usize;
                
                if i == target || target >= n.v_m.len() { continue; }

                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];

                // recycle decayed synapse
                for idx in start..end {
                    if s.weights[idx] <= 0.001 {
                        s.targets[idx] = target;
                        s.weights[idx] = 0.5; // init weight
                        break;
                    }
                }
            }
        }
    }
}
