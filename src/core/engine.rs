use std::process::id;

use crate::core::{NeuralBuffer, SynapticBuffer, SnnConfig};

pub struct SnnSystems;

impl SnnSystems {
    // System 1: Leaky Integrate and Fire
    pub fn integrate(n: &mut NeuralBuffer, c: &SnnConfig, i_ext: &[f32]) {
        let trace_decay = f32::exp(-c.dt / c.tau_stdp);

        for i in 0..c.size {
            let queue = &mut n.spike_queue[i];
            let q_len = queue.len();
            // pull from queue
            let rx_synaptic_io = queue[0];

            let leak = (-(n.v_m[i] - c.v_rest)) * (c.dt / c.tau_m);
            n.v_m[i] += leak + (i_ext[i] + rx_synaptic_io) * c.dt;


            // shift the queue
            for d in 0..q_len-1 {
                queue[d] = queue[d+1];
            }
            queue[q_len-1] = 0.;


            // decay traces - now exponential
            n.trace_pre[i] *= trace_decay;
            n.trace_post[i] *= trace_decay;
        }
    }

    // System 2: Spikes and Propagation
    pub fn spike(n: &mut NeuralBuffer, s: &SynapticBuffer, c: &SnnConfig) {
        let global_inhibition = 0.05;
        for i in 0..c.size {
            if n.v_m[i] >= n.theta[i] {
                //triggered
                //println!("Neuron {}:: DEBUG inside system_spike, voltage: {}, threshold: {}, row_offsets: {:?}", i, n.v_m[i], n.theta[i], s.row_offsets);

                n.spikes[i] += 1;
                n.v_m[i] = c.v_rest;
                n.trace_pre[i] += 1.0;

                // lateral inhibition: suppressing everyone slightly
                for j in 0..c.size {
                    n.v_m[j] -= global_inhibition;
                }

                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];

                for idx in start..end {
                    let target = s.targets[idx];
                    let weight = s.weights[idx];
                    let delay = s.delays[idx] as usize;

                    let target_q = &mut n.spike_queue[target];
                    let q_len = target_q.len();

                    // n.v_m[target] += s.weights[idx] + global_inhibition;
                    //println!("SPIKE! Neuron {} fired. Connection range: {} to {}", i, start, end);
                    // instead of firing, deposit in spike mailbox/queue
                    target_q[delay.min(q_len-1)] += weight;

                    n.trace_post[target] += 0.5;
                }

            }
        }
    }

    // System 3: STDP (Plasticity)
    pub fn stdp(n: &mut NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        let learning_rate = 0.1;
        let depression_factor = 0.02; // penalty for out-of-sync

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
        let theta_step = 0.2;

        for i in 0..c.size {
            n.theta[i] = theta_base + (n.theta[i] - theta_base) * theta_decay;
            if n.spikes[i] > 0 {
                n.theta[i] += theta_step;
            }
        }
    }

    // System 5: Weight decay
    pub fn weight_decay(synapses: &mut SynapticBuffer) {
        let decay_rate = 0.9998;
        for w in synapses.weights.iter_mut() {
            *w *= decay_rate;

            if *w < 0.001 { *w = 0.; }
        }
    }

    // System 6: Structural plasticity - birth synapses occasionally
    pub fn structural_plasticity(n: &NeuralBuffer, s: &mut SynapticBuffer) {
        let sprout_chance = 0.2;

        for i in 0..n.v_m.len() {
            // only sprout from spiking neurons
            if n.spikes[i] > 0 && rand::random::<f32>() < sprout_chance {
                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];
                
                // find weakest connection
                let mut weakest = start;
                for idx in start..end {
                    if s.weights[idx] < s.weights[weakest] {weakest = idx;}
                }

                // kill old and find far away
                if s.weights[weakest] < 0.5 {
                    let target = (rand::random::<f32>() * n.v_m.len() as f32) as usize;
                    s.targets[weakest] = target;
                    s.weights[weakest] = 1.; // init weight
                }
            }
        }
    }

    // System 7: Synaptic scaling to enable metabolic budget
    pub fn synaptic_scaling(s: &mut SynapticBuffer, c: &SnnConfig) {
        let target_total_budget = c.neuronal_budget;

        for i in 0..c.size {
            let start = s.row_offsets[i];
            let end = s.row_offsets[i+1];

            let sum : f32 = s.weights[start..end].iter().sum();

            if sum > target_total_budget {
                let scale_factor = target_total_budget / sum;
                for idx in start..end {
                    s.weights[idx] *= scale_factor;
                }
            }
        }
    }

}
