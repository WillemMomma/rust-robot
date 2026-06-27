mod robot;
use crate::robot::Robot;    
use std::thread;
use std::time::Duration;

fn main() {
    let target = 1.0;
    let handle = thread::spawn(move ||{
        let mut simbot = Robot::new("simbot");
        let dt = 0.001;
        let running = true;
        while running{  
            simbot.step(dt);
            simbot.command(target);
            println!("position: {}", simbot.read_state().position)
        }
        thread::sleep(Duration::from_millis(1));
    });

    handle.join().unwrap();
}



