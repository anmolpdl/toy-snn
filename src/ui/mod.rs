use macroquad::prelude::*;
use crate::state::SharedState;
use std::sync::Arc;

pub async fn run(state_handle: Arc<SharedState>) {
    loop {
        clear_background(LIGHTGRAY);

        let snapshot = state_handle.get_snapshot();

        let screen_w = screen_width();
        let screen_h = screen_height();

        let n = snapshot.size as f32;
        let cols = n.sqrt().ceil();
        let rows = (n/cols).ceil();

        let spacing_x = screen_w * 0.9 / cols;
        let spacing_y = screen_h * 0.8 / rows;

        let radius = (spacing_x.min(spacing_y) * 0.3).clamp(2.0, 50.0);

        let start_x = (screen_w - (cols - 1.0) * spacing_x) / 2.0;
        let start_y = (screen_h - (rows - 1.0) * spacing_y) / 2.0;

        for i in 0..snapshot.size {
            let row = (i as f32 / cols).floor();
            let col = i as f32 % cols;

            let x = start_x + col * spacing_x;
            let y = start_y + row * spacing_y;

            let v = snapshot.v_m[i];
            let theta = snapshot.theta[i];
            let is_spiking = snapshot.spikes[i];

            let intensity = ((v + 70.0) / (theta + 70.0)).clamp(0.0, 1.0);

            // style of neuron
            let body_color = if is_spiking { WHITE } else { Color::new(0.1, intensity, 0.4, 1.0) };
            let text_color = if is_spiking { YELLOW } else { GRAY} ;

            // connectivity lines
            //if i < snapshot.size -1 {
            //    draw_line(x, y, x+spacing_x, y, 2.0, DARKGRAY);
            //}
            
            // synaptic connections
            let start = snapshot.row_offsets[i];
            let end = snapshot.row_offsets[i+1];

            for idx in start..end {
                let target_id = snapshot.targets[idx];

                let t_row = (target_id as f32 / cols).floor();
                let t_col = target_id as f32 % cols;
                let tx = start_x + t_col * spacing_x;
                let ty = start_y + t_row * spacing_y;

                let w = snapshot.weights[idx];

                let thickness = (w*0.5).clamp(0.5, 10.0);
                let alpha = (w/10.0).clamp(0.1, 0.8);
                // line representing synapse
                draw_line(x, y, tx, ty, thickness, Color::new(0.4, 0.7, 1.0, alpha));
            }


            // metabolic lines
          //  let mid_x = (start_x + (start_x +spacing_x)) / 2.0;
          //  let mid_y = screen_h / 2.0;
          //  draw_text("W: [Learning...]",mid_x-40.0, mid_y-20.0, 20.0, GREEN);

            // neuron body
            draw_circle(x, y, radius, body_color);

            // threshold ring
            let ring_radius = radius + (theta + 50.0).abs()* 2.0 + 5.0;
            draw_circle_lines(x, y, ring_radius, 2.0, Color::new(1.0, 0.5, 0.0, 0.3));

            // some text
            draw_text(&format!("Neuron #{}", i), x-40.0, y-radius-20.0, 20.0, WHITE);
            draw_text(&format!("{:.2} mV", v), x-35.0, y+5.0, 15.0, WHITE);
            draw_text(&format!("0: {:.2}", theta), x-35.0, y+radius+30.0, 20.0, text_color);
        };

        // for overlay
        draw_text("SNN Observer - DEBUG", 20.0, 30.0, 25.0, WHITE);
        draw_text(&format!("UI FPS: {}", get_fps()), 20.0, 55.0, 20.0, BROWN);
        draw_text("Blue scale: Membrane potential (mV)", 20.0, 80.0, 18.0, BLUE);
        draw_text("Orange ring: Adaptive threshold (theta)", 20.0, 100.0, 18.0, ORANGE);

        next_frame().await
    }
}
