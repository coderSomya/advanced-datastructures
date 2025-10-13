#[derive(Clone, Copy)]
struct Node{
    f1: i32,
    f2: i32
    f3: &Node,
}

impl Node{
    pub fn new(f1: i32, f2: f64, f3: &Node) -> Self{
        Self{f1, f2, f3}
    }

    pub fn f1(&self) -> i32{
        self.f1
    }

    pub fn f2(&self) -> i32{
        self.f2
    }
    
    pub fn f3(&self) -> &Node{
        self.f3
    }

    pub fn set_f1(&mut self, f1: i32){
        self.f1 = f1
    }

    pub fn set_f2(&mut self, f2: i32){
        self.f2 = f2
    }

    pub fn set_f3(&mut self, f3: &Node){
        self.f3 = f3
    }
}
