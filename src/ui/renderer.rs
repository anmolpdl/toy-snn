use macroquad::prelude::*;
use crate::state::SnnSnapshot;
use crate::ui::NodeSprite;

pub struct RenderSystems;


impl RenderSystems {
  pub fn clear_bg() {
    let base_sage = Color::new(0.4, 0.55, 0.4, 1.0);
    // let center_sage = Color::new(0.45, 0.55, 0.45, 1.0);

    clear_background(base_sage);
    // draw_circle(
    //   screen_width() / 2.0, 
    //   screen_height() / 2.0, 
    //   screen_width() * 0.4, 
    //   center_sage
    // );
  }

  // System: apply repulsive and attractive forces on neurons
  pub fn apply_forces(s: &SnnSnapshot, sprites: &mut [NodeSprite], dt: f32) {
    let repulsion_s = 5.;
    let attraction_s = 1.;
    let gravity = 3.;
    
    let size = sprites.len();
    let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);

    // repulsion: neurons push away from each other
    for i in 0..size {
      for j in i+1..size {
        if i == j || sprites[j].health < 0.25 { continue; }
        let diff = sprites[i].pos - sprites[j].pos;
        let dist_sq = diff.length_squared() + 100.0; // softening factor

        let force = diff.normalize() * (repulsion_s * 1000000. / (dist_sq + 10.));
        
        sprites[i].vel += force * dt;
        sprites[j].vel -= force * dt;
      }

      // gravity: everything towards center
      let to_center = center - sprites[i].pos;
      sprites[i].vel += to_center * gravity * dt;
    }

    // attraction due to weights
    for i in 0..size {
      let start = s.row_offsets[i];
      let end = s.row_offsets[i+1];

      for idx in start..end {
        let target_id = s.targets[idx];
        let weight = s.weights[idx];

        if weight > 0.1 && target_id < size {
          let diff = sprites[target_id].pos - sprites[i].pos;
          let dist = diff.length();

          let force = diff.normalize_or_zero() * (dist * weight * weight * attraction_s);
          sprites[i].vel += force * dt;
          sprites[target_id].vel -= force * dt;
        }
      }
    }
  }

  // System: animate sprites to target positions and apply friction
  pub fn animate_physics_step(sprites: &mut [NodeSprite], dt: f32) {
    let friction = 0.8;
    let max_vel = 20.0;
    let margin = 40.0;
    let w = screen_width();
    let h = screen_height();

    for s in sprites.iter_mut() {
      s.vel = s.vel.clamp_length_max(max_vel);
      
      s.pos += s.vel * dt;
      s.vel *= friction;


      if s.pos.x < margin {
        s.pos.x = margin;
        s.vel.x *= -0.8;
      } else if s.pos.x > w - margin{
        s.pos.x = w - margin;
        s.vel.x *= -0.8;
      }

      if s.pos.y < margin {
        s.pos.y = margin;
        s.vel.y *= -0.8;
      } else if s.pos.y > h - margin {
        s.pos.y = h - margin;
        s.vel.y *= -0.8;
      }
      // clamping final values
      // s.pos.x = s.pos.x.clamp(50.0,screen_width()-50.0);
      // s.pos.y = s.pos.y.clamp(50.0,screen_height()-50.0);
    }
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

          let activity_boost = if s.spikes[i] > 0 || s.spikes[target_id] > 0 {2.} else {1.};

          let thickness = (weight * 0.5 * activity_boost).clamp(0.8, 8.0);
          let alpha = (weight/5.0).clamp(0.1, 0.4);
          let color = Color::new(
            0.1 + (weight/10.0),
            0.1 + (activity_boost/5.),
            0.3,
            alpha
          );
          // let color = Color::new(0.1, 0.1, 0.1, alpha);
          draw_line(p1.x, p1.y, p2.x, p2.y, thickness, color);
        }
      }
    }
  }

  // System: draw threshold rings
  pub fn draw_threshold_rings(s: &SnnSnapshot, sprites: &[NodeSprite]) {
    for i in 0..s.size {
      let p = sprites[i].pos;
      let theta = s.theta[i];

      let ring_r = sprites[i].size + (theta+50.0).abs() * 2.5;
      let color = Color::new(0.2, 0.3, 0.2, 0.6);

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
  pub fn draw_hud(s: &SnnSnapshot, fps: f32) {
    let main_col = Color::new(0.05, 0.1, 0.05, 0.9);
    let alert_col = Color::new(0.9, 0.7, 0.1, 1.0);

    let x = 30.0;

    // Header box
    draw_rectangle(x - 10.0, 15.0, 240.0, 85.0, Color::new(0.9, 0.9, 0.8, 0.3));

    // dynamic fps color
    let fps_col = if fps < 30.0 { alert_col } else { main_col };
    
    draw_text("SNN :: ACTIVE", x, 35.0, 22.0, main_col);
    draw_text(&format!("NEURONS: {}", s.size), x, 60.0, 20.0, main_col);
    draw_text(&format!("FPS: {}", fps), x, 80.0, 20.0, fps_col);
  }

  // System: calculate target position for each neuron
  pub fn calculate_targets(s: &SnnSnapshot, sprites: &mut [NodeSprite]) {
      let w = screen_width();
      let h = screen_height();

      // vertical padding
      let v_margin = 150.0;
      let usable_h = h - (v_margin * 2.0);

      let input_count = (s.size / 5) as f32;
      let output_count = (s.size - (s.size* 5/ 6)) as f32;


      for i in 0..s.size {
          // mapping neuron index to screen regions
          sprites[i].vel = if i < s.size / 5 {
              let norm_idx = i as f32 / (input_count-1.0).max(1.0);
              Vec2::new(w * 0.1, v_margin + norm_idx * usable_h)
          } else if i > s.size * 5/6 {
              let row = (i - s.size* 5/6) as f32;
              let norm_idx = row / (output_count - 1.0).max(1.0);
              Vec2::new(w * 0.9, v_margin + norm_idx * usable_h)
          } else {
              let idx = (i - s.size / 5) as f32;
              let cols = 8.0;

              let x_spacing = w * 0.07;
              let y_spacing = h * 0.08;

              let col = idx % cols;
              let row = (idx / cols).floor();
              Vec2::new(w * 0.25 + col * x_spacing, 180.0 + row * y_spacing)
          }
      }
  }

  // System: interpolation to target
  pub fn animate_movement(sprites: &mut [NodeSprite], dt: f32) {
      let speed = 2.0;
      let factor = 1.0 - f32::exp(-speed*dt);
      
      for s in sprites.iter_mut() {
          s.pos = s.pos.lerp(s.vel, factor);
      }
  }

  // System: animation decay to cool down pulse
  pub fn animate_sprite_energy(sprites: &mut [NodeSprite], dt: f32) {
      let node_size: f32 = 6.5 - (sprites.len() as f32 / 400.).min(6.); 
      let pulse_size: f32 = 6.5 - (sprites.len() as f32 / 400.).min(6.);
      for s in sprites.iter_mut() {
          let half_life = 0.3; // seconds for energy to drop by half
          let decay = f32::powf(0.5, dt/half_life);

          s.energy *= decay;
          if s.energy < 0.01 {s.energy = 0.0}
          s.size = node_size + s.energy * pulse_size;
      }
  }

  // System: update sprite visual traits
  pub fn update_node_sprites(s: &SnnSnapshot, sprites: &mut [NodeSprite], dt: f32) {
      for i in 0..s.size {
          let sprite = &mut sprites[i];

          if s.spikes[i] > 0 {
              // snap to large size when spiked, decay back 
              sprite.energy = 1.0;
              sprite.health = (sprite.health + 0.1).min(1.0);
          } else {
            sprite.health -= 0.05 * dt; 
          }

          let rest_color = Color::new(0.9, 0.9, 0.8, 1.0);
          let spike_color = Color::new(0.8, 0.2, 0.1, 1.0);
          
          sprite.color = Color::new(
              rest_color.r + (spike_color.r - rest_color.r) * sprite.energy,
              rest_color.g + (spike_color.g - rest_color.g) * sprite.energy,
              rest_color.b + (spike_color.b - rest_color.b) * sprite.energy,
              sprite.health
          )
      }
  }

}