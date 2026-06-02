# Toy-SNN
<img width="1198" height="851" alt="Screenshot 2026-06-02 at 17 09 45" src="https://github.com/user-attachments/assets/2b7d8ab1-7d06-4b0a-a50e-242fd452f774" />

This is a demo Spiking Neural Network with Leaky-Integrate and Fire mechanics, with a UI attached to visualize smaller networks. The code is mostly in an ECS style (read more [here](https://austinmorlan.com/posts/entity_component_system/) if you are unfamiliar).

The UI is on a different thread as an observer; the engine and UI share some state through an [Arc](https://doc.rust-lang.org/std/sync/struct.Arc.html). This drives the UI without affecting the engine, and they are on different fps. 

The Systems loop through the entities and apply the functional behavior we need. There is also a macro and corresponding UI element to keep benchmarking the systems. The current systems at a glance are:
  1. `ext_signal`: For handling the effect of external signal. Later this can extend to encoding (rate-based, population-based) etc.
  2. `lif`: For the leaky-integrate and fire mechanism.
  3. `spike`: Handles the fire part and also spike propagation.
  4. `stdp`: Spike-Timing Dependent Plasticity to modify synapses.
  5. `homeostasis`: Controls the threshold of the neurons and increases threshold when a spike occurs.
  6. `weight_decay`: Slowly drives all weights to 0 and prunes miniscule-weighted synapses.
  7. `poisson_noise`: Introduces stochastic noise into randomly sampled neurons each tick. 


## Usage
Prerequisite: have [cargo](https://github.com/rust-lang/cargo) installed.

- Run `cargo run` or `cargo run --release` for perhaps better performance.

You can also run the binary and it should work on most platforms.

## Config
Within `src/config.rs` you can modify the config parameters of the SNN. You can play around with the values, but be aware that extreme deviations may not be stable. Similarly, changing `dt` can allow you to speed up or slow down the actual engine (not the UI), but it works best within a range of `[0.1, 10.]`.
