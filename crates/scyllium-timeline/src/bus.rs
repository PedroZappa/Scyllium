//! Bounded event delivery with reliable queues and latest-value channels.

use crate::event::Event;
use crate::time::MusicalTime;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryPolicy {
    /// Every event is queued; a full queue is reported as an error.
    Reliable,
    /// Only the newest event is kept; obsolete values are intentionally replaced.
    Latest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BusStats {
    pub published: u64,
    pub delivered: u64,
    pub rejected: u64,
    pub obsolete: u64,
    pub latest_updates: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PublishError {
    QueueFull { subscription: u64 },
}

struct Shared<T> {
    senders: Mutex<Vec<(u64, SyncSender<Event<T>>)>>,
    latest: Mutex<Option<Event<T>>>,
    latest_subscribers: AtomicU64,
}

/// Publish side of an event bus. It owns no runtime clock.
pub struct EventBus<T> {
    shared: Arc<Shared<T>>,
    capacity: usize,
    next_sequence: AtomicU64,
    next_subscription_id: AtomicU64,
    stats: Mutex<BusStats>,
}

impl<T: Clone> EventBus<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            shared: Arc::new(Shared {
                senders: Mutex::new(Vec::new()),
                latest: Mutex::new(None),
                latest_subscribers: AtomicU64::new(0),
            }),
            capacity: capacity.max(1),
            next_sequence: AtomicU64::new(0),
            next_subscription_id: AtomicU64::new(0),
            stats: Mutex::new(BusStats::default()),
        }
    }

    pub fn subscribe(&self, policy: DeliveryPolicy) -> Subscription<T> {
        let id = self.next_subscription_id.fetch_add(1, Ordering::SeqCst) + 1;
        let receiver = match policy {
            DeliveryPolicy::Reliable => {
                let (sender, receiver) = mpsc::sync_channel(self.capacity);
                self.shared
                    .senders
                    .lock()
                    .expect("sender registry")
                    .push((id, sender));
                Some(receiver)
            }
            DeliveryPolicy::Latest => {
                self.shared
                    .latest_subscribers
                    .fetch_add(1, Ordering::SeqCst);
                None
            }
        };
        Subscription {
            id,
            policy,
            receiver,
            shared: Arc::clone(&self.shared),
        }
    }

    /// Publishes one event. A full reliable queue returns an explicit error;
    /// earlier subscribers may already have received the event.
    pub fn publish(
        &self,
        runtime_ns: u128,
        musical: MusicalTime,
        payload: T,
    ) -> Result<Event<T>, PublishError> {
        let sequence = self.next_sequence.fetch_add(1, Ordering::SeqCst) + 1;
        let event = Event {
            sequence,
            runtime_ns,
            musical,
            payload,
        };
        let mut stats = self.stats.lock().expect("bus stats");
        stats.published += 1;

        for (id, sender) in self.shared.senders.lock().expect("sender registry").iter() {
            match sender.try_send(event.clone()) {
                Ok(()) => stats.delivered += 1,
                Err(TrySendError::Full(_)) => {
                    stats.rejected += 1;
                    return Err(PublishError::QueueFull { subscription: *id });
                }
                Err(TrySendError::Disconnected(_)) => stats.obsolete += 1,
            }
        }

        *self.shared.latest.lock().expect("latest value") = Some(event.clone());
        stats.latest_updates += 1;
        Ok(event)
    }

    pub fn stats(&self) -> BusStats {
        *self.stats.lock().expect("bus stats")
    }

    pub fn subscriber_count(&self) -> usize {
        self.shared.senders.lock().expect("sender registry").len()
            + self.shared.latest_subscribers.load(Ordering::SeqCst) as usize
    }
}

/// Receive side of an event bus. Dropping it unsubscribes it.
pub struct Subscription<T> {
    id: u64,
    policy: DeliveryPolicy,
    receiver: Option<Receiver<Event<T>>>,
    shared: Arc<Shared<T>>,
}

impl<T> Subscription<T> {
    pub fn policy(&self) -> DeliveryPolicy {
        self.policy
    }

    pub fn recv(&self) -> Option<Event<T>> {
        self.receiver.as_ref()?.recv().ok()
    }

    pub fn try_recv(&self) -> Result<Event<T>, TryRecvError> {
        match &self.receiver {
            Some(receiver) => receiver.try_recv(),
            None => Err(TryRecvError::Empty),
        }
    }

    pub fn latest(&self) -> Option<Event<T>>
    where
        T: Clone,
    {
        if self.policy == DeliveryPolicy::Latest {
            self.shared.latest.lock().expect("latest value").clone()
        } else {
            None
        }
    }
}

impl<T> Drop for Subscription<T> {
    fn drop(&mut self) {
        if self.policy == DeliveryPolicy::Reliable {
            self.shared
                .senders
                .lock()
                .expect("sender registry")
                .retain(|(id, _)| *id != self.id);
        } else {
            self.shared
                .latest_subscribers
                .fetch_sub(1, Ordering::SeqCst);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn publish<'a>(bus: &EventBus<&'a str>, ns: u128) -> Event<&'a str> {
        bus.publish(ns, MusicalTime::default(), "payload")
            .expect("publish")
    }

    #[test]
    fn reliable_events_keep_publication_order() {
        let bus = EventBus::new(8);
        let subscription = bus.subscribe(DeliveryPolicy::Reliable);
        publish(&bus, 30);
        publish(&bus, 10);
        publish(&bus, 10);

        let first = subscription.recv().expect("first");
        let second = subscription.recv().expect("second");
        let third = subscription.recv().expect("third");
        assert_eq!([first.sequence, second.sequence, third.sequence], [1, 2, 3]);
        assert!(first > second);
        assert!(second < third);
    }

    #[test]
    fn reliable_queue_is_bounded_and_rejection_is_explicit() {
        let bus = EventBus::new(2);
        let _subscription = bus.subscribe(DeliveryPolicy::Reliable);
        publish(&bus, 10);
        publish(&bus, 20);
        assert!(matches!(
            bus.publish(30, MusicalTime::default(), "payload"),
            Err(PublishError::QueueFull { .. })
        ));
        assert_eq!(bus.stats().rejected, 1);
    }

    #[test]
    fn latest_channel_keeps_only_newest_value() {
        let bus = EventBus::new(8);
        let subscription = bus.subscribe(DeliveryPolicy::Latest);
        assert!(subscription.latest().is_none());
        publish(&bus, 10);
        let first = subscription.latest().expect("first");
        publish(&bus, 20);
        let second = subscription.latest().expect("second");
        assert_eq!(first.sequence, 1);
        assert_eq!(second.sequence, 2);
        assert_eq!(second.runtime_ns, 20);
    }

    #[test]
    fn dropped_subscription_is_removed_from_the_bus() {
        let bus = EventBus::new(4);
        let subscription = bus.subscribe(DeliveryPolicy::Reliable);
        assert_eq!(bus.subscriber_count(), 1);
        drop(subscription);
        assert_eq!(bus.subscriber_count(), 0);
        publish(&bus, 10);
        assert_eq!(bus.stats().delivered, 0);
    }

    #[test]
    fn identical_timestamps_still_get_unique_sequences() {
        let bus = EventBus::new(8);
        let subscription = bus.subscribe(DeliveryPolicy::Reliable);
        let a = publish(&bus, 99);
        let b = publish(&bus, 99);
        assert_ne!(a.sequence, b.sequence);
        assert!(a < b);
        assert_eq!(subscription.recv().expect("a").sequence, a.sequence);
    }
}
