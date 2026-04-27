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
    let initial_snapshot = state_handle.get_snapshot();
    let mut sprites: Vec<NodeSprite> = (0..initial_snapshot.size)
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
            size: 5.0,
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
    let mut current_size = 0;

    loop {
        let snapshot = state_handle.get_snapshot();
        let dt = get_frame_time();

        // if snapshot.size != current_size && snapshot.size > 0 {
        //     sprites = (0..snapshot.size)
        //         .map(|_|{
        //             let spread = 400.0;
        //             let offset = Vec2::new(
        //                 rand::gen_range(-spread, spread),
        //                 rand::gen_range(-spread, spread)
        //             );
        //             NodeSprite {
        //                 pos: Vec2::new(screen_width() / 2.0, screen_height()/ 2.0) + offset,
        //                 vel: Vec2::ZERO,
        //                 color: Color::new(0.9, 0.9, 0.8, 1.0),
        //                 size: 5.0,
        //                 energy: 0.0,
        //                 health: 1.0,
        //                 stim_glow: 0.
        //             }
        //         })
        //         .collect();

        //     // RenderSystems::calculate_targets(&snapshot, &mut sprites);
        //     current_size = snapshot.size;
        // }
     
        // doing exp. moving avg
        let current_fps = get_fps() as f32;
        smooth_fps = smooth_fps + alpha * (current_fps - smooth_fps);

        // RenderSystems::animate_movement(&mut sprites, dt);
        RenderSystems::apply_forces(&snapshot, &mut sprites, dt);
        RenderSystems::animate_physics_step(&mut sprites, dt);
        
        RenderSystems::animate_sprite_energy(&mut sprites, dt);
        RenderSystems::update_node_sprites(&snapshot, &mut sprites, dt);
        
        RenderSystems::clear_bg();
        
        RenderSystems::draw_synapses(&snapshot, &sprites);
        
        // External input
        RenderSystems::draw_ext_aura(&snapshot, &mut sprites, dt);
        
        // rendering systems
        RenderSystems::draw_threshold_rings(&snapshot, &sprites);
        RenderSystems::draw_nodes(&sprites);
        
        
        RenderSystems::draw_hud(&snapshot, smooth_fps);

        next_frame().await
    }
}