// (°F - 32) × 5/9 
pub fn fahrenheit_to_celsius(f: f64) -> f64 {
 let a = f - 32.0 ;
 let b = 5.0 / 9.0;
 a * b
}

// °F=(°C×9/5)+32
pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    let b = 9.0 / 5.0;
    let f = (c * b) + 32.0;
    f
}