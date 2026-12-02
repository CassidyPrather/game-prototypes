//! The seam between a client and the authority that runs the rules.
//!
//! Every wnrpg game is played the same way whether it is one person in a
//! browser tab or a table of friends on a server: each **seat** sees only
//! its own [`Authority::view`], sends its orders, and waits; when every
//! seat has sent orders, the authority resolves the turn and each seat is
//! told what *it* witnessed. Fog of war lives on the authority's side of
//! this line, so a client never holds information its player should not
//! have, and a networked client can be trusted with nothing.
//!
//! [`Host`] is that protocol as a plain state machine, with no transport:
//! messages in, messages out. [`LocalLink`] puts a host and one seat in
//! the same process, which is how a single-player game runs. A server is
//! the same host behind a socket; see `docs/WNRPG.md`.

use std::collections::{BTreeMap, VecDeque};

/// A player's place at the table.
pub type SeatId = u8;

/// The rules, from the host's side.
pub trait Authority {
    /// Everything one seat decides in one turn.
    type Orders: Clone;
    /// Everything one seat is allowed to know.
    type View: Clone;
    /// Something that happened while a turn resolved.
    type Event: Clone;

    /// The seats that must send orders before a turn resolves.
    fn seats(&self) -> Vec<SeatId>;

    /// What this seat can see now.
    fn view(&self, seat: SeatId) -> Self::View;

    /// Refuse orders the rules do not allow, before they are counted.
    fn check(&self, seat: SeatId, orders: &Self::Orders) -> Result<(), String>;

    /// Play out one turn with every seat's orders.
    fn resolve(&mut self, orders: &BTreeMap<SeatId, Self::Orders>);

    /// What this seat witnessed of the turn just resolved.
    fn witnessed(&self, seat: SeatId) -> Vec<Self::Event>;

    /// Whether the game is over.
    fn finished(&self) -> bool;
}

/// A message from a seat to the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToHost<O> {
    /// Ask for the current view.
    Look,
    /// This turn's orders. Sending again before the turn resolves replaces
    /// them.
    Submit(O),
    /// Take back orders already sent, to keep planning.
    Withdraw,
}

/// A message from the host to a seat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FromHost<V, E> {
    /// What the seat can see.
    View(V),
    /// The orders were refused, and why.
    Rejected(String),
    /// Orders are in from these seats; waiting on the rest.
    Waiting { ready: Vec<SeatId> },
    /// The turn resolved: what this seat saw happen, then where it stands.
    Resolved { events: Vec<E>, view: V },
    /// The world was changed by hand (a GM's edit) and here is how it looks.
    Refreshed(V),
    /// The game is over.
    Finished,
}

type Inbox<A> = VecDeque<FromHost<<A as Authority>::View, <A as Authority>::Event>>;

/// The host: collects orders, resolves turns, and keeps one outbox per seat.
pub struct Host<A: Authority> {
    authority: A,
    pending: BTreeMap<SeatId, A::Orders>,
    outbox: BTreeMap<SeatId, Inbox<A>>,
}

impl<A: Authority> Host<A> {
    #[must_use]
    pub const fn new(authority: A) -> Self {
        Self {
            authority,
            pending: BTreeMap::new(),
            outbox: BTreeMap::new(),
        }
    }

    /// The rules, for reading.
    pub const fn authority(&self) -> &A {
        &self.authority
    }

    /// Change the world by hand, between turns, and show every seat the
    /// result. This is the GM's door; nothing in a pilot uses it yet.
    pub fn edit(&mut self, f: impl FnOnce(&mut A)) {
        f(&mut self.authority);
        for seat in self.authority.seats() {
            let view = self.authority.view(seat);
            self.post(seat, FromHost::Refreshed(view));
        }
    }

    fn post(&mut self, seat: SeatId, msg: FromHost<A::View, A::Event>) {
        self.outbox.entry(seat).or_default().push_back(msg);
    }

    /// Take a message from a seat.
    pub fn receive(&mut self, seat: SeatId, msg: ToHost<A::Orders>) {
        if self.authority.finished() {
            self.post(seat, FromHost::Finished);
            return;
        }
        match msg {
            ToHost::Look => {
                let view = self.authority.view(seat);
                self.post(seat, FromHost::View(view));
            }
            ToHost::Withdraw => {
                self.pending.remove(&seat);
            }
            ToHost::Submit(orders) => {
                if let Err(why) = self.authority.check(seat, &orders) {
                    self.post(seat, FromHost::Rejected(why));
                    return;
                }
                self.pending.insert(seat, orders);
                let seats = self.authority.seats();
                if seats.iter().all(|s| self.pending.contains_key(s)) {
                    let orders = std::mem::take(&mut self.pending);
                    self.authority.resolve(&orders);
                    for s in seats {
                        let events = self.authority.witnessed(s);
                        let view = self.authority.view(s);
                        self.post(s, FromHost::Resolved { events, view });
                        if self.authority.finished() {
                            self.post(s, FromHost::Finished);
                        }
                    }
                } else {
                    let ready: Vec<SeatId> = self.pending.keys().copied().collect();
                    for s in seats {
                        self.post(
                            s,
                            FromHost::Waiting {
                                ready: ready.clone(),
                            },
                        );
                    }
                }
            }
        }
    }

    /// The next message for a seat, if any.
    pub fn take(&mut self, seat: SeatId) -> Option<FromHost<A::View, A::Event>> {
        self.outbox.get_mut(&seat)?.pop_front()
    }
}

/// How a client talks to a host, wherever the host is.
pub trait Link<O, V, E> {
    fn send(&mut self, msg: ToHost<O>);
    fn poll(&mut self) -> Option<FromHost<V, E>>;
}

/// A host in the same process, for one seat: single-player.
pub struct LocalLink<A: Authority> {
    pub host: Host<A>,
    pub seat: SeatId,
}

impl<A: Authority> LocalLink<A> {
    #[must_use]
    pub const fn new(host: Host<A>, seat: SeatId) -> Self {
        Self { host, seat }
    }
}

impl<A: Authority> Link<A::Orders, A::View, A::Event> for LocalLink<A> {
    fn send(&mut self, msg: ToHost<A::Orders>) {
        self.host.receive(self.seat, msg);
    }

    fn poll(&mut self) -> Option<FromHost<A::View, A::Event>> {
        self.host.take(self.seat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two seats each add a number; each sees only its own total.
    #[derive(Default)]
    struct Sums {
        totals: [i32; 2],
        turns: u8,
    }

    impl Authority for Sums {
        type Orders = i32;
        type View = i32;
        type Event = i32;
        fn seats(&self) -> Vec<SeatId> {
            vec![0, 1]
        }
        fn view(&self, seat: SeatId) -> i32 {
            self.totals[usize::from(seat)]
        }
        fn check(&self, _: SeatId, o: &i32) -> Result<(), String> {
            if *o < 0 { Err("no".into()) } else { Ok(()) }
        }
        fn resolve(&mut self, orders: &BTreeMap<SeatId, i32>) {
            for (s, o) in orders {
                self.totals[usize::from(*s)] += o;
            }
            self.turns += 1;
        }
        fn witnessed(&self, seat: SeatId) -> Vec<i32> {
            vec![self.totals[usize::from(seat)]]
        }
        fn finished(&self) -> bool {
            self.turns >= 2
        }
    }

    #[test]
    fn a_turn_waits_for_every_seat_and_each_sees_only_its_own() {
        let mut host = Host::new(Sums::default());
        host.receive(0, ToHost::Submit(-1));
        assert_eq!(host.take(0), Some(FromHost::Rejected("no".into())));
        host.receive(0, ToHost::Submit(3));
        assert_eq!(host.take(0), Some(FromHost::Waiting { ready: vec![0] }));
        host.receive(1, ToHost::Submit(5));
        assert_eq!(host.take(1), Some(FromHost::Waiting { ready: vec![0] }));
        assert_eq!(
            host.take(1),
            Some(FromHost::Resolved {
                events: vec![5],
                view: 5
            })
        );
        assert_eq!(
            host.take(0),
            Some(FromHost::Resolved {
                events: vec![3],
                view: 3
            })
        );
    }

    #[test]
    fn a_local_link_is_a_host_with_one_seat() {
        struct Solo(i32);
        impl Authority for Solo {
            type Orders = i32;
            type View = i32;
            type Event = ();
            fn seats(&self) -> Vec<SeatId> {
                vec![0]
            }
            fn view(&self, _: SeatId) -> i32 {
                self.0
            }
            fn check(&self, _: SeatId, _: &i32) -> Result<(), String> {
                Ok(())
            }
            fn resolve(&mut self, o: &BTreeMap<SeatId, i32>) {
                self.0 += o[&0];
            }
            fn witnessed(&self, _: SeatId) -> Vec<()> {
                vec![]
            }
            fn finished(&self) -> bool {
                false
            }
        }
        let mut link = LocalLink::new(Host::new(Solo(1)), 0);
        link.send(ToHost::Submit(2));
        assert_eq!(
            link.poll(),
            Some(FromHost::Resolved {
                events: vec![],
                view: 3
            })
        );
        link.host.edit(|s| s.0 = 10);
        assert_eq!(link.poll(), Some(FromHost::Refreshed(10)));
    }
}
