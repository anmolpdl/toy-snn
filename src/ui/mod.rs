use std::sync::Arc;

use macroquad::prelude::*;
use crate::{state::{SharedState}, ui::renderer::RenderSystems};

mod renderer;
// pub use renderer::UISystem;

pub struct NodeSprite {
    pub pos: Vec2,
    pub target_pos: Vec2, // keep for interpolation when re-ordering
    pub color: Color,
    pub size: f32,
    pub energy: f32,
}

pub async fn run(state_handle: Arc<SharedState>) {
    let initial_snapshot = state_handle.get_snapshot();
    let mut sprites: Vec<NodeSprite> = (0..initial_snapshot.size)
        .map(|_| NodeSprite {
            pos: Vec2::new(screen_width()/2.0, screen_height()/2.0),
            target_pos: Vec2::ZERO,
            color: BLUE,
            size: 5.0,
            energy: 0.
        })
        .collect();

    // initial layout pass
    RenderSystems::calculate_targets(&initial_snapshot, &mut sprites);

    let mut smooth_fps = 60.0;
    let alpha = 0.01; // smoother

    loop {
        let snapshot = state_handle.get_snapshot();
        let dt = get_frame_time();

        // doing exp. moving avg
        let current_fps = get_fps() as f32;
        smooth_fps = smooth_fps + alpha * (current_fps - smooth_fps);


        RenderSystems::animate_movement(&mut sprites, dt);
        RenderSystems::update_node_sprites(&snapshot, &mut sprites, dt);
        RenderSystems::animate_sprite_energy(&mut sprites, dt);

        if is_key_pressed(KeyCode::Space) {
            RenderSystems::calculate_targets(&snapshot, &mut sprites);
        }

        // rendering systems
        RenderSystems::clear_bg();
        RenderSystems::draw_synapses(&snapshot, &sprites);
        RenderSystems::draw_threshold_rings(&snapshot, &sprites);
        RenderSystems::draw_nodes(&sprites);
        RenderSystems::draw_hud(&snapshot, smooth_fps);

        next_frame().await
    }
}