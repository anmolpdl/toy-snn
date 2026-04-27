use crate::core::{NeuralBuffer, SynapticBuffer, SnnConfig};

pub struct Pulse {
    pub(crate) magnitude: f32,
    pub(crate) duration: f32,
    pub(crate) interval: f32
}
pub enum ExtSignal<'a> {
    SinPulse{pulse: Pulse, offset: f32, group_size: f32, group_offset: usize},
    MigratingFood{amplitude: f32, migration_period: f32, current_food_index: &'a mut usize, visited_stack: &'a mut Vec<usize>, stack_memory: usize},
}

pub struct SnnSystems;

impl SnnSystems {


    // System 0: External signal input
    pub fn ext_signal(choice: ExtSignal, sim_time: f32, s: &SynapticBuffer, c: &SnnConfig, i_ext: &mut[f32]) {
        // i_ext.fill(0.);
        match choice {
            ExtSignal::SinPulse{pulse, offset, group_size, group_offset}=> { 
                let local_time = sim_time + offset;
                let time_in_period = local_time % pulse.interval;
                if time_in_period < pulse.duration {
                    let progress = (sim_time % pulse.interval) / pulse.duration;
                    let amplitude = (progress * std::f32::consts::PI).sin();

                    for i in 0..((c.n_neurons as f32 * group_size).ceil() as usize) {
                        i_ext[i + group_offset] = pulse.magnitude * amplitude;
                        // println!("Group offset: {group_offset}")
                    }
                }
            },
            
            ExtSignal::MigratingFood{amplitude, migration_period, current_food_index, visited_stack, stack_memory} => { 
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
        let trace_decay = f32::exp(-c.dt / c.stdp_tau);

        for i in 0..c.n_neurons {
            let queue = &mut n.spike_queue[i];
            let q_len = queue.len();

            // pull from queue
            let rx_synaptic_io = queue[0];

            if rx_synaptic_io > 0. {
                n.trace_post[i] += 0.5; // just touched by a signal
            }

            let leak = (-(n.v_m[i] - c.v_rest)) * (c.dt / c.lif_tau_m);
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
        for i in 0..c.n_neurons {
            if n.v_m[i] >= n.theta[i] {
                //triggered
                //println!("Neuron {}:: DEBUG inside system_spike, voltage: {}, threshold: {}, row_offsets: {:?}", i, n.v_m[i], n.theta[i], s.row_offsets);

                n.spikes[i] += 1;
                n.v_m[i] = c.v_rest;
                n.trace_pre[i] += 1.0;


                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];

                for j in 0..c.n_neurons {
                    n.v_m[j] -= c.spike_global_inhibition;
                }

                for idx in start..end {
                    let target = s.targets[idx];
                    let weight = s.weights[idx];
                    let delay = s.delays[idx] as usize;

                    let target_q = &mut n.spike_queue[target];
                    let q_len = target_q.len();

                    n.v_m[target] += s.weights[idx] + c.spike_global_inhibition;
                    //println!("SPIKE! Neuron {} fired. Connection range: {} to {}", i, start, end);
                    // instead of firing, deposit in spike mailbox/queue
                    // target_q[delay.min(q_len-1)] += weight;
                    // also lateral inhibition
                    target_q[delay.min(q_len-1)] += weight - c.spike_global_inhibition;

                    n.trace_post[target] += 0.5;
                }

            }
        }
    }

    // System 3: STDP (Plasticity)
    pub fn stdp(n: &mut NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        for i in 0..c.n_neurons {
            let start = s.row_offsets[i];
            let end = s.row_offsets[i+1];
            // causal -> look at trace_post
            if n.spikes[i] > 0 {
                for idx in start..end {
                    let target = s.targets[idx];
                    let w = s.weights[idx];

                    let delta_w = (n.trace_post[target] - c.stdp_depression_factor) * c.stdp_learning_rate * (c.w_max - w);
                    s.weights[idx] = (w + delta_w * c.dt).clamp(0.0, c.w_max);
                }
            }

            // anti-causal -> look at trace_pre
            for idx in start..end {
                let target = s.targets[idx];
                if n.spikes[target] > 0 {
                    let w = s.weights[idx];

                    // depress stronger synapses more
                    let delta_w = (n.trace_pre[i] - c.stdp_depression_factor) * c.stdp_learning_rate* w;

                    s.weights[idx] = (w + delta_w * c.dt).clamp(0., c.w_max);
                }
            }
        }
    }

    // System 4: Homeostasis of threshold
    pub fn homeostasis(n: &mut NeuralBuffer, c: &SnnConfig) {
        let theta_decay = f32::exp(-c.dt / c.homeostasis_tau);
        for i in 0..c.n_neurons {
            n.theta[i] = c.homeostasis_theta_base + (n.theta[i] - c.homeostasis_theta_base) * theta_decay;
            if n.spikes[i] > 0 {
                n.theta[i] += c.homeostasis_theta_step;
            }
        }
    }

    // System 5: Weight decay
    pub fn weight_decay(synapses: &mut SynapticBuffer, c: &SnnConfig) {
        let decay_factor = f32::exp(-c.dt/ c.weight_decay_tau);
        for w in synapses.weights.iter_mut() {
            *w *= decay_factor;

            if *w < 0.5 { *w = 0.; }
        }
    }

    // System 6: Structural plasticity - birth synapses occasionally
    pub fn structural_plasticity(n: &NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        let sprout_prob = c.structural_sprout_chance * c.dt;
        for i in 0..n.v_m.len() {
            // only sprout from spiking neurons
            if n.spikes[i] > 0 && (rand::random::<f32>() < sprout_prob) {
                // println!("SProuting when prob: {sprout_prob}");

                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];
                
                // find weakest connection
                let mut weakest = start;
                for idx in start..end {
                    if s.weights[idx] < s.weights[weakest] {weakest = idx;}
                }

                // kill old and find far away
                if s.weights[weakest] < 0.1 {
                    let target = (rand::random::<f32>() * c.n_neurons as f32) as usize;
                    if target == i { continue; } // avoid self-loop
                    s.targets[weakest] = target;
                    s.weights[weakest] = 0.2 * c.w_max; // init weight

                    let q_limit = n.spike_queue[target].len() as f32;
                    s.delays[weakest] = (rand::random::<f32>() * (q_limit - 1.) + 1.) as u32;
                    // println!("SProuting when prob: {sprout_prob}, from {weakest} to {target}");
                }

            }
        }
    }

    // System 7: Synaptic scaling to enable metabolic budget
    pub fn metabolic_budget(s: &mut SynapticBuffer, c: &SnnConfig) {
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
