pub fn km_per_hour_to_meters_per_second(km_h: f64) -> f64 {
    let km_to_m = km_h * 1000.0;
    let second = 3600.0; 
    km_to_m / second
}
