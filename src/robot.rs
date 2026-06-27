// Single absolute servo simulated robot with the low level control and read commands 
pub struct Robot {
    pub name: String,
    position: f64, // single joint angle in rad
    velocity: f64,
    torque: f64,
    mass: f64,
    link_length: f64,
    target: f64,
    kp: f64,
    kd: f64
}

pub struct RobotState{
    pub position: f64,
    pub velocity: f64,
    pub torque: f64
}

impl Robot {
    pub fn new(name: &str) -> Robot{
        Robot { 
            name:name.to_string(), 
            position: 0.0, 
            velocity: 0.0, 
            torque: 0.0 ,
            mass: 2.0,
            link_length: 1.0,
            target: 0.0,
            kp: 10.0,
            kd: 5.0
        }
    }

    pub fn read_state(&self) -> RobotState{
        RobotState{ 
            position: self.position,
            velocity: self.velocity,
            torque: self.torque
        }
    }

    pub fn command(&mut self, target_rad: f64){
        self.target = target_rad
    }

    pub fn step(&mut self, dt: f64){
        let g = 9.81;
        let inertia = self.mass * self.link_length.powi(2);
        let torque_ctrl = self.kp * (self.target - self.position) - self.kd * self.velocity;
        let torque_gravity= self.mass*g*self.link_length*self.position.sin();
        self.torque = torque_ctrl + torque_gravity;
        let alpha = self.torque / inertia;
        self.velocity += alpha * dt;
        self.position += self.velocity *dt;

    }
}