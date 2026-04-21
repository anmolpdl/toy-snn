use std::sync::Arc;

use macroquad::prelude::*;
use crate::{state::{SharedState, SnnSnapshot}, ui::renderer::RenderSystems};

mod renderer;
// pub use renderer::UISystem;

pub struct NodeSprite {
    pub pos: Vec2,
    pub target_pos: Vec2, // keep for interpolation when re-ordering
    pub color: Color,
    pub size: f32,
}

pub struct UISystems;

impl UISystems {
    // System: calculate target position for each neuron
    pub fn calculate_targets(s: &SnnSnapshot, sprites: &mut [NodeSprite]) {
        let w = screen_width();
        let h = screen_height();

        for i in 0..s.size {
            // mapping neuron index to screen regions
            sprites[i].target_pos = if i < s.size / 5 {
                Vec2::new(w * 0.1, 100.0 + (i as f32 * 45.0))
            } else if i > s.size * 5/6 {
                let row = (i - s.size* 5/6) as f32;
                Vec2::new(w * 0.9, 100.0 + row * 45.0)
            } else {
                let idx = i - s.size / 5;
                let cols = 10.0;
                Vec2::new(w * 0.3 + (idx as f32 % cols) * 60.0, 150.0 + (idx as f32 / cols).floor() * 60.0)
            }
        }
    }

    // System: interpolation to target
    pub fn animate_movement(sprites: &mut [NodeSprite], dt: f32) {
        let lerp = 5.0 * dt;
        for v in sprites.iter_mut() {
            v.pos = v.pos.lerp(v.target_pos, lerp);
        }
    }

    // System: update sprite visual traits
    pub fn update_node_sprites(s: &SnnSnapshot, sprites: &mut [NodeSprite]) {
        for i in 0..s.size {
            let sprite = &mut sprites[i];
            let is_spiking = s.spikes[i];

            // snap to large size when spiked, decay back 
            let target_size = if is_spiking {10.0} else {5.0};
            sprite.size = sprite.size + (target_size - sprite.size) * 0.2;

            // color: brightness depending on membrane potential
            let intensity = ((s.v_m[i] + 70.0)/40.0).clamp(0.0, 1.0);
            sprite.color = if is_spiking {
                WHITE
            } else {
                Color::new(0.0, 0.4 * intensity, 0.8 * intensity, 1.0)
            };
        }
    }

}

pub async fn run(state_handle: Arc<SharedState>) {
    let initial_snapshot = state_handle.get_snapshot();
    let mut sprites: Vec<NodeSprite> = (0..initial_snapshot.size)
        .map(|_| NodeSprite {
            pos: Vec2::new(screen_width()/2.0, screen_height()/2.0),
            target_pos: Vec2::ZERO,
            color: BLUE,
            size: 5.0,
        })
        .collect();

    // initial layout pass
    UISystems::calculate_targets(&initial_snapshot, &mut sprites);

    loop {
        let snapshot = state_handle.get_snapshot();
        let dt = get_frame_time();

        UISystems::animate_movement(&mut sprites, dt);
        UISystems::update_node_sprites(&snapshot, &mut sprites);

        if is_key_pressed(KeyCode::Space) {
            UISystems::calculate_targets(&snapshot, &mut sprites);
        }

        // rendering systems
        RenderSystems::clear_bg();
        RenderSystems::draw_synapses(&snapshot, &sprites);
        RenderSystems::draw_threshold_rings(&snapshot, &sprites);
        RenderSystems::draw_nodes(&sprites);
        RenderSystems::draw_hud(&snapshot);

        next_frame().await
    }
}