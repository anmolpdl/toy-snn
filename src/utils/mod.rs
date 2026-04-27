macro_rules! sys_benchmark {
  ($metrics: expr, $name: expr, $body: expr) => {
    let start = Instant::now();
    let result = $body;
    let elapsed = start.elapsed().as_nanos() as f64;

    metrics.record($name, elapsed);
    result
  }
}