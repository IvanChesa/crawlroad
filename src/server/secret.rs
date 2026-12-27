//! Who can come in.
//!
//! The program opens the browser with a ticket, that goes after the `#` of the
//! address: it is not sent to any server, and the page takes it away at once.
//! It is used once, for a key that the page sends in a header with each
//! request. A cookie would not do: it is shared by every port of this computer,
//! and the browser would send it for any page that asks.

use std::time::{Duration, Instant};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;

/// Long enough to start a browser that was closed.
const TICKET_LIFE: Duration = Duration::from_secs(600);
/// Tickets that are remembered, to know a used one when it comes back.
const TICKETS_MAX: usize = 200;

/// Something that nobody can guess. It has no way of being printed by mistake.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new() -> Self {
        let mut bytes = [0; 32];
        // Without this nothing of what follows is safe.
        getrandom::fill(&mut bytes).expect("the system gives random numbers");
        Self(BASE64_URL_SAFE_NO_PAD.encode(bytes))
    }

    pub fn told(&self) -> &str {
        &self.0
    }

    /// It takes the same time whatever is wrong.
    pub fn is(&self, other: &str) -> bool {
        let (own, other) = (self.0.as_bytes(), other.as_bytes());
        let different = own.iter().zip(other).fold(0, |all, (a, b)| all | (a ^ b));
        own.len() == other.len() && std::hint::black_box(different) == 0
    }
}

struct Ticket {
    secret: Secret,
    made: Instant,
    /// The key that was given for it.
    key: Option<Secret>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    Unknown,
    TooOld,
    AlreadyUsed,
}

#[derive(Default)]
pub struct Door {
    tickets: Vec<Ticket>,
}

impl Door {
    pub fn new_ticket(&mut self) -> Secret {
        if self.tickets.len() >= TICKETS_MAX {
            // One that nobody used, before one that leaves a page outside.
            let unused = self.tickets.iter().position(|t| t.key.is_none());
            self.tickets.remove(unused.unwrap_or(0));
        }
        let secret = Secret::new();
        self.tickets.push(Ticket {
            secret: secret.clone(),
            made: Instant::now(),
            key: None,
        });
        secret
    }

    /// The key for a ticket. `key` is the one that the page already has, if it
    /// has one: then the ticket can come twice.
    ///
    /// If somebody else comes with a used ticket, one of the two has stolen it.
    /// There is no way to know which, so the key stops working for both.
    pub fn enter(&mut self, ticket: &str, key: Option<&str>) -> Result<Secret, Refused> {
        self.enter_at(ticket, key, Instant::now())
    }

    fn enter_at(
        &mut self,
        ticket: &str,
        key: Option<&str>,
        now: Instant,
    ) -> Result<Secret, Refused> {
        let mut tickets = self.tickets.iter_mut();
        let known = tickets.find(|known| known.secret.is(ticket));
        let known = known.ok_or(Refused::Unknown)?;
        match &known.key {
            Some(given) if key.is_some_and(|key| given.is(key)) => Ok(given.clone()),
            Some(_) => {
                // Not `None`, that would make it a new ticket.
                known.key = Some(Secret::new());
                Err(Refused::AlreadyUsed)
            }
            None if now.duration_since(known.made) > TICKET_LIFE => Err(Refused::TooOld),
            None => Ok(known.key.insert(Secret::new()).clone()),
        }
    }

    pub fn opens(&self, key: &str) -> bool {
        let mut keys = self.tickets.iter().filter_map(|t| t.key.as_ref());
        keys.any(|known| known.is(key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_long_and_different() {
        let (one, other) = (Secret::new(), Secret::new());
        assert_eq!(one.told().len(), 43);
        assert!(one.is(one.told()) && !one.is(other.told()));
        assert!(!one.is("") && !one.is(&one.told()[1..]));
        assert!(!one.is(&format!("{}x", one.told())));
    }

    #[test]
    fn a_ticket_is_used_once() {
        let mut door = Door::default();
        let ticket = door.new_ticket();
        assert!(!door.opens(ticket.told()), "a ticket is not a key");
        let key = door.enter(ticket.told(), None).ok().unwrap();
        assert!(door.opens(key.told()));
        // The same page, that asks again.
        let again = door.enter(ticket.told(), Some(key.told())).ok().unwrap();
        assert!(again.is(key.told()) && door.opens(key.told()));
        // Somebody else: neither of them stays.
        let other = door.enter(ticket.told(), None);
        assert_eq!(other.err(), Some(Refused::AlreadyUsed));
        assert!(!door.opens(key.told()));
        let back = door.enter(ticket.told(), Some(key.told()));
        assert_eq!(back.err(), Some(Refused::AlreadyUsed));
        for wrong in ["", "x", key.told()] {
            assert_eq!(door.enter(wrong, None).err(), Some(Refused::Unknown));
        }
    }

    #[test]
    fn a_ticket_does_not_last() {
        let mut door = Door::default();
        let ticket = door.new_ticket();
        let later = Instant::now() + TICKET_LIFE + Duration::from_secs(1);
        let refused = door.enter_at(ticket.told(), None, later);
        assert_eq!(refused.err(), Some(Refused::TooOld));
    }

    #[test]
    fn old_tickets_do_not_fill_the_memory_nor_close_a_page() {
        let mut door = Door::default();
        let ticket = door.new_ticket();
        let key = door.enter(ticket.told(), None).ok().unwrap();
        (0..TICKETS_MAX * 2).for_each(|_| drop(door.new_ticket()));
        assert_eq!(door.tickets.len(), TICKETS_MAX);
        assert!(door.opens(key.told()));
    }
}
