use laravel::event::Event;

pub mod discord;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}
