use json::object;

pub struct Food {
    pub name : String ,
    pub calories : (String , String),
    pub fats : f64,
    pub carbs : f64,
    pub proteins: f64,
    pub nbr_of_portions: f64, 
}

fn round_two(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}


pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut total_cals = 0.0;
    let mut total_carbs = 0.0;
    let mut total_proteins = 0.0;
    let mut total_fats = 0.0;

    for food in foods {
        let kcal_str = food.calories.1.trim_end_matches("kcal").trim();
        let kcal: f64 = kcal_str.parse().unwrap_or(0.0);

        total_cals += kcal * food.nbr_of_portions;
        total_carbs += food.carbs * food.nbr_of_portions;
        total_proteins += food.proteins * food.nbr_of_portions;
        total_fats += food.fats * food.nbr_of_portions;
    }

    object!{
    "cals": round_two(total_cals),
    "carbs": round_two(total_carbs),
    "proteins": round_two(total_proteins),
    "fats": round_two(total_fats),      
    }

}