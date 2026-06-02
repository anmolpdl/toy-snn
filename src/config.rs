use crate::core::SnnConfig;

pub const SNN_CONFIG: SnnConfig = SnnConfig {
  n_neurons: 20,
  connectivity: 3., // per neuron connectivity
  dt: 1., // in ms

  w_max: 1.,

  v_rest: 0.,
  lif_tau_m: 8.0,
  stdp_tau: 24.0,
  
  max_spike_delay: 16,
  
  spike_global_inhibition: 0.005, // how much each spike inhibits
  
  stdp_learning_rate: 0.02, // how fast to learn
  stdp_depression_factor: 0.0001, // penalty for out-of-sync

  homeostasis_tau: 500.,
  homeostasis_theta_base: 1.,
  homeostasis_theta_step: 0.01,

  weight_decay_tau: 25000.,
  
  poisson_noise_intensity: 1.,
  poisson_noise_density: 0.01,

  structural_sprout_chance: 0.1,
  
  synaptic_neuronal_budget: 25.0,
  metabolic_scaling_tau: 2000.,
  metabolic_scaling_poisson: 0.1,

};