
#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn push(&mut self, value: T) {
        let new_node = Node {
            value,
            next: self.head.take().map(Box::new),
        };

        self.head = Some(new_node);
    }

    pub fn pop(&mut self) {
        if let Some(node) = self.head.take() {
            self.head = node.next.map(|n| *n);
        }
    }

    pub fn len(&self) -> usize {
        let mut count = 0;

        if let Some(node) = &self.head {
            count += 1;

            let mut current = &node.next;

            while let Some(next_node) = current {
                count += 1;
                current = &next_node.next;
            }
        }

        count
    }
}
