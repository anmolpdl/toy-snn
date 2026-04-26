use crate::core::{NeuralBuffer, SynapticBuffer, SnnConfig};

pub struct Pulse {
    pub(crate) magnitude: f32,
    pub(crate) duration: f32,
    pub(crate) interval: f32
}
pub enum ExtSignal<'a> {
    SinPulse{pulse: Pulse, offset: f32, group_size: f32},
    MigratingFood{amplitude: f32, migration_period: f32, current_food_index: &'a mut usize, visited_stack: &'a mut Vec<usize>, stack_memory: usize},
}

pub struct SnnSystems;

impl SnnSystems {


    // System 0: External signal input
    pub fn ext_signal(choice: ExtSignal, sim_time: f32, s: &SynapticBuffer, c: &SnnConfig, i_ext: &mut[f32]) {
        match choice {
            ExtSignal::SinPulse{pulse, offset, group_size}=> { 
                if (sim_time + offset) % pulse.interval < pulse.duration {
                    let progress = (sim_time % pulse.interval) / pulse.duration;
                    let amplitude = (progress * std::f32::consts::PI).sin();

                    for i in 0..((c.n_neurons as f32 * group_size).ceil() as usize) {
                        i_ext[i] = pulse.magnitude * amplitude;
                    }
                }
            },
            
            ExtSignal::MigratingFood{amplitude, migration_period, current_food_index, visited_stack, stack_memory} => { 
                i_ext.fill(0.);

                
                if sim_time % migration_period < 0.0001 {
                    let start = s.row_offsets[*current_food_index];
                    let end = s.row_offsets[*current_food_index + 1];

                    let mut strongest_neighbor = *current_food_index;
                    let mut max_w = -1.;

                    for idx in start..end {
                        if s.weights[idx] > max_w && !visited_stack.contains(&s.targets[idx]) {
                            max_w = s.weights[idx];
                            strongest_neighbor = s.targets[idx];
                        }
                    }

                    if strongest_neighbor != *current_food_index {
                        visited_stack.push(*current_food_index);
                        if visited_stack.len() > stack_memory { visited_stack.remove(0);}
                        *current_food_index = strongest_neighbor;
                    } else {
                        *current_food_index = (rand::random::<f32>() * c.n_neurons as f32) as usize;
                        visited_stack.clear();
                    }

                }
                i_ext[*current_food_index] = amplitude;
            }

        }
    }


    // System 1: Leaky Integrate and Fire
    pub fn lif(n: &mut NeuralBuffer, c: &SnnConfig, i_ext: &[f32]) {
        let trace_decay = f32::exp(-1. / c.stdp_tau);

        for i in 0..c.n_neurons {
            let queue = &mut n.spike_queue[i];
            let q_len = queue.len();
            // pull from queue
            let rx_synaptic_io = queue[0];

            let leak = (-(n.v_m[i] - c.v_rest)) * (1./ c.lif_tau_m);
            n.v_m[i] += leak + (i_ext[i] + rx_synaptic_io);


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
        for i in 0..c.n_neurons {
            if n.v_m[i] >= n.theta[i] {
                //triggered
                //println!("Neuron {}:: DEBUG inside system_spike, voltage: {}, threshold: {}, row_offsets: {:?}", i, n.v_m[i], n.theta[i], s.row_offsets);

                n.spikes[i] += 1;
                n.v_m[i] = c.v_rest;
                n.trace_pre[i] += 1.0;

                // lateral inhibition: suppressing everyone slightly
                for j in 0..c.n_neurons {
                    n.v_m[j] -= c.spike_global_inhibition;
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
        for i in 0..c.n_neurons {
            if n.spikes[i] > 0 {
                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];

                for idx in start..end {
                    let target = s.targets[idx];

                    let delta_w = (n.trace_post[target] - c.stdp_depression_factor) * c.stdp_learning_rate;
                    s.weights[idx] = (s.weights[idx] + delta_w).clamp(0.0, 5.0);
                }
            }
        }
    }

    // System 4: Homeostasis of threshold
    pub fn homeostasis(n: &mut NeuralBuffer, c: &SnnConfig) {
        for i in 0..c.n_neurons {
            n.theta[i] = c.homeostasis_theta_base + (n.theta[i] - c.homeostasis_theta_base) * c.homeostasis_theta_decay;
            if n.spikes[i] > 0 {
                n.theta[i] += c.homeostasis_theta_step;
            }
        }
    }

    // System 5: Weight decay
    pub fn weight_decay(synapses: &mut SynapticBuffer, c: &SnnConfig) {
        for w in synapses.weights.iter_mut() {
            *w *= c.weight_decay_rate;

            if *w < 0.001 { *w = 0.; }
        }
    }

    // System 6: Structural plasticity - birth synapses occasionally
    pub fn structural_plasticity(n: &NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        for i in 0..n.v_m.len() {
            // only sprout from spiking neurons
            if n.spikes[i] > 0 && rand::random::<f32>() < c.structural_sprout_chance {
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
        for i in 0..c.n_neurons {
            let start = s.row_offsets[i];
            let end = s.row_offsets[i+1];

            let sum : f32 = s.weights[start..end].iter().sum();

            if sum > c.synaptic_neuronal_budget {
                let scale_factor = c.synaptic_neuronal_budget / sum;
                for idx in start..end {
                    s.weights[idx] *= scale_factor;
                }
            }
        }
    }

}
