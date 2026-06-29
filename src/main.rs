mod robot;
use crate::robot::Robot;    
use crate::robot::RobotState;
use crate::robot::Message;
use std::thread;
use std::time::Duration;
use std::sync::{Arc,Mutex};
use std::sync::mpsc;
use std::io;
fn main() {
    let (sender, receiver) = mpsc::channel();
    let message = Message::SetTarget(0.5);
    sender.send(message).unwrap();
    let state = Arc::new(Mutex::new(RobotState{position: 0.0, velocity: 0.0, torque:0.0}));
    let state_simbot= Arc::clone(&state);
    let input_handler = sender.clone();
    thread::spawn(move ||{
        std::io::stdin().lines();

    }
    );
    thread::spawn(move ||{
        let mut simbot = Robot::new("simbot");
        let dt = 0.02;
        let mut target = 0.0;
        loop { 
            // match works like if this do this with each arm indicated by the return arrow executes 
            // code and this also can act as the guard clause
            match receiver.try_recv(){
                Ok(Message::SetTarget(t))=>target=t,
                Ok(Message::Quit) => break,
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => break, 
            }
            simbot.step(dt);
            simbot.command(target);
            let mut robotstate = state_simbot.lock().unwrap();
            *robotstate = simbot.read_state();
            drop(robotstate);
            thread::sleep(Duration::from_millis(20));
        }
    });
    loop {
        println!("Resulting robot position {}", state.lock().unwrap().position);
        thread::sleep(Duration::from_millis(20));
    }
}



