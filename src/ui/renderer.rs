use macroquad::prelude::*;
use crate::state::SnnSnapshot;
use crate::ui::NodeSprite;

pub struct RenderSystems;

impl RenderSystems {
  pub fn clear_bg() {
    clear_background(Color::new(0.01, 0.01, 0.02, 1.0));
  }

  // System: draw synapse connections between neurons
  pub fn draw_synapses(s: &SnnSnapshot, sprites: &[NodeSprite]) {
    for i in 0..s.size {
      let start = s.row_offsets[i];
      let end = s.row_offsets[i+1];
      let p1 = sprites[i].pos;

      for idx in start..end {
        let weight = s.weights[idx];
        
        if weight > 0.05 {
          let target_id = s.targets[idx];
          let p2 = sprites[target_id].pos;

          let thickness = (weight * 0.8).clamp(0.5, 5.0);
          let alpha = (weight/5.0).clamp(0.02, 0.4);
          draw_line(p1.x, p1.y, p2.x, p2.y,
            thickness, Color::new(0.3, 0.6, 1.0, alpha));
        }
      }
    }
  }

  // System: draw threshold rings
  pub fn draw_threshold_rings(s: &SnnSnapshot, sprites: &[NodeSprite]) {
    for i in 0..s.size {
      let p = sprites[i].pos;
      let theta = s.theta[i];

      let ring_r = sprites[i].size + (theta+50.0).abs() * 2.0;
      let color = Color::new(1.0, 0.5, 0.0, 0.1);

      draw_circle_lines(p.x, p.y, ring_r, 1.0, color);
    }
  }

  // System: neuron sprites using the interpolated data
  pub fn draw_nodes(sprites: &[NodeSprite]) {
    for s in sprites {
      draw_circle(s.pos.x, s.pos.y, s.size, s.color);
    }
  }

  // System: HUD
  pub fn draw_hud(s: &SnnSnapshot) {
    let x = 20.0;
    draw_text("SNN :: ACTIVE", x, 30.0, 18.0, WHITE);
    draw_text(&format!("POOLS: {}", s.size), x, 50.0, 16.0, GRAY);
    draw_text(&format!("FPS: {}", get_fps()), x, 70.0, 16.0, GRAY);
  }
}