use std::simd::prelude::*;
type F32Vec = f32x8;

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
        match choice {
            ExtSignal::SinPulse{pulse, offset, group_size, group_offset}=> { 
                let local_time = sim_time + offset;
                let time_in_period = local_time % pulse.interval;
                if time_in_period < pulse.duration {
                    let progress = time_in_period / pulse.duration;
                    let amplitude = (progress * std::f32::consts::PI).sin();
                                        
                    for i in 0..((c.n_neurons as f32 * group_size).ceil() as usize) {
                        i_ext[i + group_offset] = pulse.magnitude * amplitude;
                    }
                }
            },
            
            ExtSignal::MigratingFood{amplitude, migration_period, current_food_index, visited_stack, stack_memory} => { 
                if sim_time % migration_period < c.dt {
                    let start = s.row_offsets[*current_food_index];
                    let end = s.row_offsets[*current_food_index + 1];

                    let mut strongest_neighbor = *current_food_index;
                    let mut max_w = 0.0001;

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
            let q_idx = i * c.max_spike_delay + n.queue_ptr;
            let rx_synaptic_io = n.spike_queue[q_idx];

            if rx_synaptic_io > 0. {
                n.trace_post[i] += 0.5; // just touched by a signal
            }
            // pull from queue

            let total_current = -(n.v_m[i] - c.v_rest) + i_ext[i] + rx_synaptic_io;
            n.v_m[i] += total_current * (c.dt / c.lif_tau_m);


            // clear what we read
            n.spike_queue[q_idx] = 0.;

            // decay traces - now exponential
            n.trace_pre[i] *= trace_decay;
            n.trace_post[i] *= trace_decay;
        }

        // increment queue pointer
        n.queue_ptr = (n.queue_ptr + 1) % c.max_spike_delay;
    }

    // System 2: Spikes and Propagation
    pub fn spike(n: &mut NeuralBuffer, s: &SynapticBuffer, c: &SnnConfig) {
        let mut spike_count = 0;
        for i in 0..c.n_neurons {
            // reset from previous frame
            // n.spiking[i] = false;
            if n.v_m[i] >= n.theta[i] {
                //triggered
                //println!("Neuron {}:: DEBUG inside system_spike, voltage: {}, threshold: {}, row_offsets: {:?}", i, n.v_m[i], n.theta[i], s.row_offsets);
                spike_count += 1;

                n.spiking[i] = true;
                n.v_m[i] = c.v_rest;
                n.trace_pre[i] += 1.0;


                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];

                // for j in 0..c.n_neurons {
                //     n.v_m[j] -= c.spike_global_inhibition;
                // }

                for idx in start..end {
                    let target = s.targets[idx];
                    let weight = s.weights[idx];
                    let delay = s.delays[idx] as usize;

                    let write_tick = (n.queue_ptr + delay) % c.max_spike_delay;
                    let q_idx = target * c.max_spike_delay + write_tick;
                    
                    n.spike_queue[q_idx] += weight;
                    // target_q[delay.min(q_len-1)] += weight + c.spike_global_inhibition;
                }
            }
        }

        if spike_count > 0 {
            let total_inhibition = spike_count as f32 * c.spike_global_inhibition;
            for v in n.v_m.iter_mut() {
                *v -= total_inhibition;
            }
        }
    }

    // System 3: STDP (Plasticity)
    pub fn stdp(n: &mut NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        for i in 0..c.n_neurons {
            let start = s.row_offsets[i];
            let end = s.row_offsets[i+1];

            // let pre_spiking = n.v_m[i] >= n.theta[i];
            let pre_spiking = n.spiking[i];

            for idx in start..end {
                let target = s.targets[idx];
                // let post_spiking = n.v_m[target] >= n.theta[target];
                let post_spiking = n.spiking[target];
                
                // causal -> look at trace_post
                if pre_spiking {
                    let ltp_tax = 0.15;
                    let w = s.weights[idx];
                    let delta_w = (n.trace_post[target] - ltp_tax).max(-0.1) * c.stdp_learning_rate * (c.w_max - w);
                    if delta_w.abs() > 1e-6 {
                        s.weights[idx] = (w + delta_w * c.dt).clamp(0.0, c.w_max);
                    }
                }
                
                // anti-causal -> look at trace_pre
                if post_spiking {
                    let w = s.weights[idx];
                    let strength_penalty = 1. + (w / c.w_max);

                    // depress stronger synapses more
                    let delta_w = n.trace_pre[i] * c.stdp_depression_factor * c.stdp_learning_rate * w * strength_penalty;
                    if delta_w.abs() > 1e-6 {
                        s.weights[idx] = (w - delta_w * c.dt).clamp(0., c.w_max);
                    }
                }
            }
        }
    }

    // System 4: Homeostasis of threshold
    pub fn homeostasis(n: &mut NeuralBuffer, c: &SnnConfig) {
        let theta_decay = f32::exp(-c.dt / c.homeostasis_tau);
        for i in 0..c.n_neurons {
            n.theta[i] = c.homeostasis_theta_base + (n.theta[i] - c.homeostasis_theta_base) * theta_decay;
            if n.v_m[i] >= n.theta[i] {
                n.theta[i] += c.homeostasis_theta_step;
            }
        }
    }

    // System 5: Weight decay
    pub fn weight_decay(synapses: &mut SynapticBuffer, c: &SnnConfig) {
        let decay_factor = f32::exp(-c.dt/ c.weight_decay_tau);
        for w in synapses.weights.iter_mut() {
            // if *w > 2. { *w *= decay_factor.powf(0.5); } // less decay for bigger weights??
            *w *= decay_factor;
            

            if *w < 0.005 * c.w_max { *w = 0.; } // snap too small weights to 0
        }
    }

    // System 5a: Weight decay with SIMD
    pub fn weight_decay_simd(synapses: &mut SynapticBuffer, c: &SnnConfig) {
        let decay_factor = f32::exp(-c.dt/ c.weight_decay_tau);
        let decay_simd = F32Vec::splat(decay_factor);
        let min_threshold = F32Vec::splat(0.001);
        let zero = F32Vec::splat(0.);

        let (prefix, middle, suffix) = synapses.weights.as_simd_mut::<8>();

        for chunk in middle {
            let mut w = *chunk * decay_simd;

            let mask = w.simd_ge(min_threshold);
            *chunk = mask.select(w, zero);
        }

        // leftovers with normal logic
        for w in prefix.iter_mut().chain(suffix.iter_mut()) {
            *w *= decay_factor;
            if *w < 0.001 { *w = 0.; }
        }

    }

    // System 6: Structural plasticity - birth synapses occasionally
    pub fn structural_plasticity(n: &NeuralBuffer, s: &mut SynapticBuffer, c: &SnnConfig) {
        let sprout_prob = c.structural_sprout_chance * c.dt;
        for i in 0..n.v_m.len() {
            // only sprout from spiking neurons
            if n.spiking[i] && (rand::random::<f32>() < sprout_prob) {
                let start = s.row_offsets[i];
                let end = s.row_offsets[i+1];
                
                // check first if at least one connection
                if start < end {
                    let mut weakest = start;
                    for idx in start..end {
                        if s.weights[idx] < s.weights[weakest] {weakest = idx;}
                    }
    
                    // kill old and find far away
                    if s.weights[weakest] < 0.01 * c.w_max {
                        let target = (rand::random::<f32>() * c.n_neurons as f32) as usize;
                        if target == i { continue; } // avoid self-loop
                        s.targets[weakest] = target;
                        s.weights[weakest] = 0.08 * c.w_max; // init weight
    
                        // let q_limit: f32 = n.spike_queue[target].len() as f32;
                        s.delays[weakest] = (rand::random::<f32>() * (c.max_spike_delay as f32 - 1.) + 1.) as u32;
                        // println!("SProuting when prob: {sprout_prob}, from {weakest} to {target}");
                    }
                }

            }
        }
    }

    // System 7: Synaptic scaling to enable metabolic budget
    pub fn metabolic_budget(s: &mut SynapticBuffer, c: &SnnConfig) {
        let scale_factor: f32 = c.dt / c.metabolic_scaling_tau;

        for i in 0..c.n_neurons {
            let start = s.row_offsets[i];
            let end = s.row_offsets[i+1];

            let sum : f32 = s.weights[start..end].iter().sum();

            if sum > c.synaptic_neuronal_budget {
                let overflow = (sum - c.synaptic_neuronal_budget) / sum;
                let decay = 1. - (overflow * scale_factor);
                for idx in start..end {
                    s.weights[idx] *= decay;
                }
            }
        }
    }

    // System 7a: Synaptic scaling with Metabolic Budget but Poisson-based
    pub fn metabolic_budget_poisson(s: &mut SynapticBuffer, c: &SnnConfig) {
        let scale_factor: f32 = c.dt / c.metabolic_scaling_tau;

        let n_checks = (c.n_neurons as f32 * c.metabolic_scaling_poisson) as usize;
        for _ in 0..n_checks {
            let i = (rand::random::<f32>() * c.n_neurons as f32).floor() as usize;

            let start = s.row_offsets[i];
            let end = s.row_offsets[i+1];

            let sum : f32 = s.weights[start..end].iter().sum();


            if sum > c.synaptic_neuronal_budget {
                let overflow = (sum - c.synaptic_neuronal_budget) / sum;
                let decay = 1. - (overflow * scale_factor);
                for idx in start..end {
                    s.weights[idx] *= decay;
                }
            }
        }
    }


    // System 8: Poisson firing - some noise for everyone
    pub fn poisson_noise(n: &mut NeuralBuffer, c: &SnnConfig) {
        let n_fluxs = (c.n_neurons as f32 * c.poisson_noise_density * c.dt) as usize;
        for _ in 0..n_fluxs {
            let idx = (rand::random::<f32>() * c.n_neurons as f32).floor() as usize;
            n.v_m[idx] += (rand::random::<f32>() - 0.5) * c.poisson_noise_intensity;
        }
    }

}
