
fn main() {
    println!("Hello, world!");

    let mut mockrobot = Robot.new(name: "mock", position: 1.12, velocity: 1.12, torque: 1.12 );
    state = mockrobot.read_state();

    println!("servo value is {}",state)
}

