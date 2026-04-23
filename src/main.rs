mod core;
mod state;
mod ui;

use std::thread;
use std::time::{Duration, Instant};

use macroquad::input::{KeyCode, is_key_pressed};

use crate::core::{SnnCore};
use crate::core::engine::SnnSystems;
use crate::state::SharedState;
use std::sync::Arc;

fn main() {
    let mut n_neurons = 20 * 4;
    let mut connectivity = 0.3 / 4.;

    let mut sim_time = 0.;
    
    let mut current_seed_idx = 0;
    let mut visited_stack: Vec<usize> = Vec::new();
    // custom pulse every X ms
    // let pulse_interval_a = 180.;
    // let pulse_interval_b = 137.;
    // let pulse_duration_a = 160.;
    // let pulse_duration_b = 107.;

    // 1. State
    let shared_state = Arc::new(SharedState::new());
    let ui_handle = shared_state.clone();

    // 2. SNN Core thread
    thread::spawn(move || {
        let mut snn = SnnCore::new(n_neurons, connectivity);
        shared_state.publish_snapshot(
            &snn.neurons.v_m,
            &snn.neurons.spikes,
            &snn.neurons.theta,
            &snn.synapses.weights,
            &snn.synapses.targets,
            &snn.synapses.row_offsets,
        );        
        

        let mut i_ext = vec![0.0; n_neurons];
        let mut last_real_time = Instant::now(); 
        let dt = 1.0;
        let mut accumulated_time = 0.0;
        let mut tick_counter = 0;
        
        let mut last_report = Instant::now();
        let mut last_publish = Instant::now();
        let publish_interval = Duration::from_millis(8);
        // Main ECS Loop
        loop {
            // register engine runs/s 
            tick_counter += 1;
            if last_report.elapsed() >= Duration::from_secs(10) {
                println!("Engine speed: {} Hz", tick_counter);
                tick_counter = 0;
                last_report = Instant::now();
            }

            // Checking for resize
            let current_snap = shared_state.get_snapshot();
            if current_snap.size != snn.neurons.v_m.len() && current_snap.size != 0 {
                println!("Resizing Core to {}", current_snap.size);
                n_neurons = current_snap.size;
                
                snn = SnnCore::new(n_neurons, connectivity);
                i_ext = vec![0.0; n_neurons];
            }

            
            accumulated_time += last_real_time.elapsed().as_secs_f32() * 1000.0;
            last_real_time = Instant::now();
            let mut did_update = false;
            
            // let group_size = n_neurons / 10;
            
            // let second_group_idx = n_neurons * 4/5;
            // let relay_interval = 1000.;
            // let pulse_duration = 100.;
            // let casual_delay = 500.;

            while accumulated_time >= dt {
                // increase simulation time
                sim_time += dt;

                i_ext.fill(0.);
                // if !(sim_time % pulse_interval_a < pulse_duration) && !(sim_time % pulse_interval_b < pulse_duration) {
                // }
                // manual signal injection
                // if sim_time % pulse_interval_a < pulse_duration_a {
                //     let progress = (sim_time % pulse_interval_a) / pulse_duration_a;
                //     let amplitude = (progress * std::f32::consts::PI).sin();
                    
                //     // heartbeat
                //     for i in 0..group_size {
                //         i_ext[i] = 1000.0 * amplitude;
                //     }
                // } 
                // if (sim_time+100.) % pulse_interval_b < pulse_duration_b {
                //     let progress = (sim_time % pulse_interval_b) / pulse_duration_b;
                //     let amplitude = (progress * std::f32::consts::PI).cos();
                //     // rival heartbeat
                //     for i in  second_group_idx..second_group_idx+group_size {
                //         i_ext[i] = 1200.0 * amplitude;
                //     }
                // } 

                // if sim_time % relay_interval < pulse_duration {
                //     let progress = (sim_time % relay_interval) / pulse_duration;
                //     let amplitude = (progress * std::f32::consts::PI).sin();
                    
                //     // heartbeat
                //     for i in 0..group_size {
                //         i_ext[i] = 2000.0 * amplitude;
                //         // i_ext[i] = 3000.0;
                //     }
                // }
                
                // let b_start_time = sim_time % relay_interval;
                // if b_start_time > casual_delay && b_start_time < (casual_delay + pulse_duration) {
                //     let progress = (b_start_time - casual_delay) / pulse_duration;
                //     let amplitude = (progress * std::f32::consts::PI).sin();
                    
                //     // heartbeat
                //     for i in second_group_idx..second_group_idx+group_size {
                //         i_ext[i] = 1000.0 * amplitude;
                //         // i_ext[i] = 3000.0;
                //     }
                // }

                // migrating wave
                // let migration_speed: f32 = 0.0005;
                // let center_idx = ((sim_time * migration_speed).sin() * 0.5 + 0.5) * (n_neurons as f32);
                // let window_size = 5.;
                // for i in 0..n_neurons {
                //     let dist = (i as f32 - center_idx).abs();
                //     if dist < window_size {
                //         i_ext[i] = 400. * (1.0 - dist/window_size);
                //     }
                // }
                
                // migrating food
                if sim_time % 1000. < 0.0001 {
                    let start = snn.synapses.row_offsets[current_seed_idx];
                    let end = snn.synapses.row_offsets[current_seed_idx+1];

                    // find strongest neighbor
                    let mut best_neighbor = current_seed_idx;
                    let mut max_w = -1.;

                    for idx in start..end {
                        if snn.synapses.weights[idx] > max_w && !visited_stack.contains(&snn.synapses.targets[idx]) {
                            max_w = snn.synapses.weights[idx];
                            best_neighbor = snn.synapses.targets[idx];
                        }
                    }

                    if best_neighbor != current_seed_idx {
                        visited_stack.push(current_seed_idx);
                        if visited_stack.len() > 12 { visited_stack.remove(0); }
                        current_seed_idx = best_neighbor;
                    } else {
                        // if stuck jump
                        current_seed_idx = (rand::random::<f32>() * n_neurons as f32) as usize;
                        visited_stack.clear();
                    }

                    // current_seed_idx = best_neighbor;
                }

                let start = snn.synapses.row_offsets[current_seed_idx];
                let end = snn.synapses.row_offsets[current_seed_idx];

                i_ext[current_seed_idx] = 500.;
                for idx in start..end {
                    let target = snn.synapses.targets[idx];
                    i_ext[target] = 100.;
                }

                
                SnnSystems::integrate(&mut snn.neurons, &snn.config, &i_ext);
                
                SnnSystems::spike(&mut snn.neurons, &snn.synapses, &snn.config);
                
                SnnSystems::stdp(&mut snn.neurons, &mut snn.synapses, &snn.config);

                SnnSystems::homeostasis(&mut snn.neurons, &snn.config);

                SnnSystems::weight_decay(&mut snn.synapses);

                SnnSystems::structural_plasticity(&snn.neurons, &mut snn.synapses);
                
                SnnSystems::synaptic_scaling(&mut snn.synapses, &snn.config);

                accumulated_time -= dt;
                did_update = true;
            }

            if did_update & (last_publish.elapsed() >= publish_interval) {
                shared_state.publish_snapshot(
                    &snn.neurons.v_m,
                    &snn.neurons.spikes,
                    &snn.neurons.theta,
                    &snn.synapses.weights,
                    &snn.synapses.targets,
                    &snn.synapses.row_offsets,
                );
                snn.neurons.spikes.fill(0);
                last_publish = Instant::now();
            }

            thread::yield_now();
        }
    });

    // 3. UI on main
    macroquad::Window::from_config(
        macroquad::window::Conf {
            window_title: "SNN ECS Observer".to_string(),
            window_width: 1200,
            window_height: 1000,
            high_dpi: true,
            ..Default::default()
        },
        ui::run(ui_handle)
    );
}
