use kdk_platform::{Event, Input, Swipe};

struct Cases {
    events: Vec<Event>,
}

impl From<Vec<Event>> for Cases {
    fn from(events: Vec<Event>) -> Self {
        Cases { events }
    }
}

impl Input for Cases {
    fn poll(&mut self) -> Option<Event> {
        if self.events.is_empty() {
            None
        } else {
            let removed = self.events.remove(0);
            Some(removed)
        }
    }
}

#[test]
fn poll_draining() {
    let events = vec![Event::Page, Event::Swipe(Swipe::Left), Event::Enter];
    let mut input = Cases::from(events);

    assert_eq!(input.poll(), Some(Event::Page));
    assert_eq!(input.poll(), Some(Event::Swipe(Swipe::Left)));
    assert_eq!(input.poll(), Some(Event::Enter));
    assert_eq!(input.poll(), None);
    assert_eq!(input.poll(), None);
}

#[test]
fn input_is_object_safe() {
    let mut cases = Cases::from(vec![Event::Touch(10, 20)]);
    let input: &mut dyn Input = &mut cases;
    assert_eq!(input.poll(), Some(Event::Touch(10, 20)));
}
