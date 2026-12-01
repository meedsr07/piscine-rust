
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Role {
    CEO,
    Manager,
    Worker,
}

impl From<&str> for Role {
    fn from(role: &str) -> Self {
        match role {
            "CEO" => Role::CEO,
            "Manager" => Role::Manager,
            _ => Role::Worker,
        }
    }
}

#[derive(Debug)]
pub struct WorkEnvironment {
    pub grade: Link,
}

pub type Link = Option<Box<Worker>>;

#[derive(Debug)]
pub struct Worker {
    pub role: Role,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> Self {
        Self {
            grade: None,
        }
    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        let old_grade = self.grade.take();

        let worker = Worker {
            name: name.to_string(),
            role: Role::from(role),
            next: old_grade,
        };

        self.grade = Some(Box::new(worker));
    }

    pub fn remove_worker(&mut self) -> Option<String> {
        match self.grade.take() {
            Some(mut worker) => {
                self.grade = worker.next.take();
                Some(worker.name)
            }
            None => None,
        }
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        match &self.grade {
            Some(worker) => {
                Some((worker.name.clone(), worker.role))
            }
            None => None,
        }
    }
}
