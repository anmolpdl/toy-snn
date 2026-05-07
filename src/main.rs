#![feature(portable_simd)]

macro_rules! sys_benchmark {
  ($metrics: expr, $name: expr, $body: expr) => {
    let start = Instant::now();
    $body;
    let elapsed = start.elapsed().as_nanos() as f32;

    let entry = $metrics.entry($name.to_string()).or_insert(elapsed);
    *entry = *entry * 0.95 + elapsed * 0.05;
  }
}

mod core;
mod state;
mod ui;

use std::collections::HashMap;
use std::thread;
use std::time::{Duration, Instant};

use crate::core::{SnnCore};
use crate::core::engine::{Pulse, SnnSystems, ExtSignal};
use crate::state::SharedState;
use std::sync::Arc;


fn main() {
    // let n_neurons: usize = 20 * 40;
    // let connectivity = 0.3 / 40.;
    // 1. State
    let shared_state = Arc::new(SharedState::new());
    let ui_handle = shared_state.clone();
    
    // 2. SNN Core thread
    thread::spawn(move || {
        let mut sim_time = 0.;

        // Initialize core
        let mut snn = SnnCore::new();

        // Initialize external inputs
        let mut i_ext = vec![0.0; snn.config.n_neurons];

        // Timing variables for publishing
        let mut last_real_time = Instant::now(); 
        let mut accumulated_time = 0.0;
        let mut tick_counter = 0;
        
        let mut last_report = Instant::now();
        let mut last_publish = Instant::now();
        let publish_interval = Duration::from_millis(8);
        let report_interval = Duration::from_secs(1);
        // timing ends

        // util: sys metrics macro
        let mut engine_metrics = HashMap::<String, f32>::new();
        // util: sys metrics macro ends
        
        // init for migrating food
        let mut visited_stack: Vec<usize> = Vec::new();
        let mut current_food_index: usize = 0;
        // init for migrating food ends

        // Main ECS Loop
        loop {
            // register engine runs/s 
            tick_counter += 1;
            if last_report.elapsed() >= report_interval {
                println!("Engine speed: {} Hz", tick_counter);
                tick_counter = 0;
                last_report = Instant::now();
            }
            
            accumulated_time += last_real_time.elapsed().as_secs_f64() * 1000.0;
            last_real_time = Instant::now();
            let mut did_update = false;
            

            while accumulated_time >= snn.config.dt as f64 {
                // increase simulation time
                sim_time += 1.;

                i_ext.fill(0.);

                // Sin Pulses staggered
                // SnnSystems::ext_signal(
                //     ExtSignal::SinPulse { 
                //         pulse: Pulse {
                //             magnitude: 30.,
                //             duration: 400.,
                //             interval: 400.,
                //         }, 
                //         offset: 0., 
                //         group_size: 0.03, // has to be ratio 
                //         group_offset: 0
                //     }, 
                //     sim_time, 
                //     &snn.synapses, 
                //     &snn.config, 
                //     &mut i_ext
                // );

                // SnnSystems::ext_signal(
                //     ExtSignal::SinPulse { 
                //         pulse: Pulse {
                //             magnitude: 50.,
                //             duration: 50.,
                //             interval: 250.,
                //         }, 
                //         offset: 120., 
                //         group_size: 0.03, // has to be ratio 
                //         group_offset: (&snn.config.n_neurons* 3 / 5) as usize
                //     }, 
                //     sim_time, 
                //     &snn.synapses, 
                //     &snn.config, 
                //     &mut i_ext
                // );


                // // Migrating food
                SnnSystems::ext_signal(
                    core::engine::ExtSignal::MigratingFood {
                        amplitude: 100., 
                        migration_period: 250., 
                        current_food_index: &mut current_food_index,
                        visited_stack: &mut visited_stack, 
                        stack_memory: 6
                    }, 
                    sim_time,
                    &snn.synapses, 
                    &snn.config, 
                    &mut i_ext
                );
                
                sys_benchmark![engine_metrics, "lif", SnnSystems::lif(&mut snn.neurons, &snn.config, &i_ext)];
                sys_benchmark![engine_metrics, "spike", SnnSystems::spike(&mut snn.neurons, &snn.synapses, &snn.config)];
                sys_benchmark![engine_metrics, "stdp", SnnSystems::stdp(&mut snn.neurons, &mut snn.synapses, &snn.config)];
                sys_benchmark![engine_metrics, "homeostasis", SnnSystems::homeostasis(&mut snn.neurons, &snn.config)];
                sys_benchmark![engine_metrics, "weight_decay", SnnSystems::weight_decay(&mut snn.synapses, &snn.config)];
                // sys_benchmark![engine_metrics, "weight_decay_simd", SnnSystems::weight_decay_simd(&mut snn.synapses, &snn.config)];
                // sys_benchmark![engine_metrics, "sprout", SnnSystems::structural_plasticity(&snn.neurons, &mut snn.synapses, &snn.config)];
                // sys_benchmark![engine_metrics, "budget", SnnSystems::metabolic_budget(&mut snn.synapses, &snn.config)];
                // sys_benchmark![engine_metrics, "budget_poisson", SnnSystems::metabolic_budget_poisson(&mut snn.synapses, &snn.config)];
                sys_benchmark![engine_metrics, "noise", SnnSystems::poisson_noise(&mut snn.neurons, &snn.config)];

                accumulated_time -= snn.config.dt as f64;
                did_update = true;
            }

            if did_update & (last_publish.elapsed() >= publish_interval) {
                shared_state.publish_snapshot(
                    snn.config.dt,
                    snn.config.n_neurons,
                    &snn.neurons.v_m,
                    &snn.neurons.spiking,
                    &snn.neurons.theta,
                    &snn.synapses.weights,
                    &snn.synapses.targets,
                    &snn.synapses.row_offsets,
                    &i_ext,
                    &engine_metrics
                );
                
                
                // snn.neurons.spiking.fill(false);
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
