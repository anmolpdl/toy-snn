use std::sync::Arc;

use macroquad::prelude::*;
use crate::{state::{SharedState}, ui::renderer::RenderSystems};

mod renderer;
// pub use renderer::UISystem;

// Sprite components
pub struct NodeSprite {
    pub pos: Vec2,
    pub vel: Vec2, // keep for interpolation when re-ordering
    pub color: Color,
    pub size: f32,
    pub energy: f32,
    pub health: f32, // 1: Healthy, 0: dead

    pub stim_glow: f32, // remember external stimulus for a while
}

pub async fn run(state_handle: Arc<SharedState>) {
    let mut initial_snapshot = state_handle.get_snapshot();

    // wait till snapshot is filled with something
    while initial_snapshot.n_neurons < 1 {
        next_frame().await;
        initial_snapshot = state_handle.get_snapshot();
    }
    
    let mut sprites: Vec<NodeSprite> = (0..initial_snapshot.n_neurons)
        .map(|_| {
        let spread = 400.0;
        let offset = Vec2::new(
            rand::gen_range(-spread, spread),
            rand::gen_range(-spread, spread)
        );
        NodeSprite {
            pos: Vec2::new(screen_width()/2.0, screen_height()/2.0) + offset,
            vel: Vec2::ZERO,
            color: BLUE,
            size: 7.0,
            energy: 0.,
            health: 1.,
            stim_glow: 0.
        }
        })
        .collect();

    // initial layout pass
    // RenderSystems::calculate_targets(&initial_snapshot, &mut sprites);

    let mut smooth_fps = 60.0;
    let alpha = 0.01; // smoother
    // let ui_physics_dt = get_frame_time();

    let mut frame_counter: u64 = 0;

    // locking fps
    let frame_time_target = 1. / 60.; // target fps
    let mut last_frame_time = get_time();

    loop {
        let start_time = get_time();
        let delta_time = start_time - last_frame_time;
        
        if delta_time > frame_time_target {
            let snapshot = state_handle.get_snapshot();
            
            // locking fps
            let ui_physics_dt = delta_time as f32;
            last_frame_time = start_time;
    
            // doing exp. moving avg
            let current_fps = get_fps() as f32;
            smooth_fps = smooth_fps + alpha * (current_fps - smooth_fps);
    
            frame_counter += 1;
            
            // Only calculating forces every 8th frame:
            if frame_counter % 8 == 0 {
                RenderSystems::apply_forces(&snapshot, &mut sprites, ui_physics_dt);
            }
    
            RenderSystems::animate_physics_step(&mut sprites, ui_physics_dt);
            
            RenderSystems::animate_sprite_energy(&mut sprites, snapshot.dt);
            RenderSystems::update_node_sprites(&snapshot, &mut sprites, snapshot.dt);
            
            RenderSystems::clear_bg();
            
            RenderSystems::draw_synapses(&snapshot, &sprites);
            
            // External input
            RenderSystems::draw_ext_aura(&snapshot, &mut sprites, snapshot.dt);
            
            RenderSystems::draw_nodes(&sprites);
            
            RenderSystems::draw_threshold_rings(&snapshot, &sprites);
            
            
            RenderSystems::draw_hud(&snapshot, smooth_fps);
    
            next_frame().await;
        } else {
            std::thread::yield_now();
        }
        
    }
}