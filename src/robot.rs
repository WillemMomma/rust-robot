struct Robot {
    name: String,
    position: f64,
    velocity: f64,
    torque: f64,
}

impl Robot {
    fn new(name: &str, position: f64, velocity: f64, torque: f64) -> Robot{
        Robot { name:name.to_string(), position, velocity, torque }
    }

    fn read_state(&self) -> f64{
        self.position;
        self.velocity;
        self.torque;
    }
}