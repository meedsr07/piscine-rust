mod mall;

pub use mall::*;
use std::collections::HashMap;
pub fn biggest_store(mall: &Mall) -> (String, Store) {
    let mut biggest: Option<(&String, &Store)> = None;

    for floor in mall.floors.values() {
        for (name, store) in &floor.stores {
            if biggest.is_none()|| store.square_meters > biggest.unwrap().1.square_meters{
                biggest = Some((name, store));
            }
        }
    }

    let (name, store) = biggest.unwrap();

    (name.clone(), store.clone())
}



pub fn highest_paid_employee(mall: &Mall) -> Vec<(String, Employee)> {
    let mut highest_salary = 0.0;

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for employee in store.employees.values() {
                if employee.salary > highest_salary {
                    highest_salary = employee.salary;
                }
            }
        }
    }

    let mut employees = Vec::new();

    for floor in mall.floors.values() {
        for store in floor.stores.values() {
            for (name, employee) in &store.employees {
                if employee.salary == highest_salary {
                    employees.push((name.clone(), employee.clone()));
                }
            }
        }
    }

    employees
}

// Number of employees: 13

pub fn nbr_of_employees(mall : &Mall) -> usize {
    let mut count : usize = 0 ;
    for _ in mall.guards.values()  {
        count+=1;
    }
    for floor in  mall.floors.values() {
        for store in floor.stores.values() {
            for _ in store.employees.values() {
                count+=1;
            }
        }
    }
    count
}

pub fn check_for_securities(mall: &mut Mall,available_guards: HashMap<String, Guard>) {
    let mut total_area = 0 ;
    let mut current_guards = 0 ;
    let mut  required_guards =  0 ;
    for floor in mall.floors.values() {
        total_area+= floor.size_limit;
    }
    for _ in mall.guards.values() {
        current_guards+=1 ;
    }

    let space = (total_area.div_ceil(200) );   
    if space > current_guards {
        required_guards = space - current_guards
    }
    if required_guards > 0 {
        let mut added = 0  ;
        for (name , guard) in available_guards {
            if added == required_guards {
                break;
            }
            mall.hire_guard(name , guard);
            added+=1;
        }
    }

}


pub fn cut_or_raise(mall: &mut Mall) {
    for floor in mall.floors.values_mut() {
        for store in floor.stores.values_mut() {
            for employee in store.employees.values_mut() {
                let hours = employee.working_hours.1 - employee.working_hours.0;

                let amount = employee.salary * 0.10;

                if hours >= 10 {
                    employee.raise(amount);
                } else {
                    employee.cut(amount);
                }
            }
        }
    }
}