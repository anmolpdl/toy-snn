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
    let repulsion_s = 2.8;
    let attraction_s = 1.5;
    let gravity = 7.;
    
    let size = sprites.len();
    let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);

    // life hack to stop maybe crashing once n_neurons exceeds a big number 
    // disable repulsion and gravity then
    if size < 7000 {

      // repulsion: neurons push away from each other
      for i in 0..size {
        for j in i+1..size {
          if i == j { continue; }
          let diff = sprites[i].pos - sprites[j].pos;
          let dist_sq = diff.length_squared() + 100.0; // softening factor
  
          if dist_sq > 0.01 {
            let mut force = diff.normalize() * (repulsion_s * 1000000. / (dist_sq + 10.));
            if sprites[i].health < 0.25 && sprites[j].health < 0.25  { force *= (sprites[i].health * sprites[j].health).min(0.001); }
            sprites[i].vel += force * dt;
            sprites[j].vel -= force * dt;
          }
        }
  
        // gravity: everything towards center
        let to_center = center - sprites[i].pos;
        sprites[i].vel += to_center * gravity * dt;
      }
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
    for i in 0..s.n_neurons {
      let start = s.row_offsets[i];
      let end = s.row_offsets[i+1];
      let p1 = sprites[i].pos;

      for idx in start..end {
        let weight = s.weights[idx];
        
        if weight > 0.05 {
          let target_id = s.targets[idx];
          let p2 = sprites[target_id].pos;

          let activity_boost = if s.v_m[i] > s.theta[i] || s.v_m[target_id] > s.theta[target_id] {2.} else {1.};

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
    for i in 0..s.n_neurons {
      let p = sprites[i].pos;
      let theta = s.theta[i];

      let ring_r = sprites[i].size + (theta + 50.0).abs() * 0.1;
      let color = Color::new(0.1, 0.2, 0.15, 0.7);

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
    let x = 30.0;
    let color = WHITE;
    
    let metrics_count = s.sys_metrics.len() as f32;
    let box_height = 105. + (metrics_count * 20.);


    // Header box
    draw_rectangle(x - 10.0, 15.0, 240.0, box_height, Color::new(0.9, 0.9, 0.8, 0.3));
    
    draw_text("SNN :: ACTIVE", x, 35.0, 22.0, color);
    draw_text(&format!("NEURONS: {}", s.n_neurons), x, 60.0, 20.0, color);
    draw_text(&format!("FPS: {}", fps), x, 80.0, 20.0, color);

    let total_ns: f32 = s.sys_metrics.values().sum();
    let total_us  = (total_ns.round() / 1000.);

    draw_text(&format!("Total load: {total_us} us / dt"), x, 105., 18., color);

    let mut y_offset = 130.;
    let mut sorted_metrics: Vec<_> = s.sys_metrics.iter().collect();
    sorted_metrics.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap_or(std::cmp::Ordering::Equal) );
    
    for (name, time) in sorted_metrics {
      let sys_percent = (time * 0.1 / total_us).round();
      let text = format!("{}: {}%", name.to_uppercase(), sys_percent);
      draw_text(&text, x, y_offset, 18., Color::new(0.8, 0.8, 0.7, 1.0));
      y_offset += 20.;
    }
  }

  // System: animation decay to cool down pulse
  pub fn animate_sprite_energy(sprites: &mut [NodeSprite], dt: f32) {
      let node_size: f32 = 6. - (sprites.len() as f32 / 400.).min(6.); 
      let pulse_size: f32 = 8.5 - (sprites.len() as f32 / 400.).min(6.);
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
      for i in 0..s.n_neurons {
          let sprite = &mut sprites[i];
          
          sprite.energy *= f32::exp(-dt / 1000.);
          sprite.health *= f32::exp(-dt / 5000.);
          
          if s.spiking[i] {
            // snap to large size when spiked, decay back 
            sprite.energy = 1.0;
            sprite.health = (sprite.health + 0.15).min(1.0);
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


  pub fn draw_ext_aura(s: &SnnSnapshot, sprites: &mut [NodeSprite], dt: f32) {
    let decay_tau = 10.;
    let decay_factor = f32::exp(-dt/decay_tau);

    for i in 0..s.n_neurons {
      let ext_val = s.i_ext[i];
      let sprite = &mut sprites[i];

      if ext_val > 0. {
        sprite.stim_glow = (sprite.stim_glow + (ext_val / 10.) * dt).min(1.);
      }
      
      sprite.stim_glow *= decay_factor;
      

      if sprite.stim_glow > 0.01 {
        let glow_radius = sprite.size * (1. + sprite.stim_glow);
        let alpha = (sprite.stim_glow * 0.4).clamp(0.2, 0.7);

        draw_circle(sprite.pos.x, sprite.pos.y, glow_radius, Color::new(0.2, 0.2, 0.7, alpha));
      }
    }
  }
}