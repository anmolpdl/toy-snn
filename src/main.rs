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
    let mut n_neurons = 1000;
    let mut connectivity = 0.001;

    let mut resize_tick = 0;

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

            // manual input
            let rand_choice = (rand::random::<f32>() * (n_neurons as f32 /10.)).ceil() as usize;
            i_ext[rand_choice] = 500.0; //manual injection
            // i_ext[2] = 250.0;
            
            accumulated_time += last_real_time.elapsed().as_secs_f32() * 1000.0;
            last_real_time = Instant::now();
            let mut did_update = false;

            while accumulated_time >= dt {
                // i_ext[0] = 500.0; //manual injection
                // i_ext[2] = 250.0;
                
                // snn.system_integrate(&i_ext);
                SnnSystems::integrate(&mut snn.neurons, &snn.config, &i_ext);
                // snn.system_spike();
                SnnSystems::spike(&mut snn.neurons, &snn.synapses, &snn.config);
                // snn.system_stdp();
                SnnSystems::stdp(&mut snn.neurons, &mut snn.synapses, &snn.config);

                SnnSystems::homeostasis(&mut snn.neurons, &snn.config);
                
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

            // resizing logic
            // if tick_counter - resize_tick >= 10000000 {
            //     n_neurons += 10;
            //     println!("RESIZING to {}", n_neurons);
            //     connectivity -= 0.02;
            //     snn = SnnCore::new(n_neurons, connectivity);
            //     shared_state.publish_snapshot(
            //         &snn.neurons.v_m,
            //         &snn.neurons.spikes,
            //         &snn.neurons.theta,
            //         &snn.synapses.weights,
            //         &snn.synapses.targets,
            //         &snn.synapses.row_offsets,
            //     );
            //     i_ext = vec![0.0; n_neurons];
                
            //     resize_tick = tick_counter;
            // }
            
            thread::yield_now();

            //thread::sleep(Duration::from_micros(100));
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
