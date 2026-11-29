//! Waiting for a service to be said to be healthy or unhealthy.
//!
//! Its status is set before what it has become is said, so that whoever
//! reads it on hearing the event finds it so already; whoever acts on its
//! becoming so waits for the saying as well ([`crate::service`]'s `said`),
//! so that what they do next comes after the event.

use crate::Hosting;
use crate::service::Status;

impl Hosting {
    /// Waits until the service `name` is `status` and that has been said
    /// (`service.healthy`, `service.unhealthy`), and gives true; false
    /// where there is no such service, or nobody looks after it any more
    /// before it is. It waits as long as that takes: whoever asks bounds it.
    pub async fn said_to_be(&self, name: &str, status: Status) -> bool {
        let Some(service) = self.service(name) else { return false };
        let mut state = service.state.subscribe();
        loop {
            let now = state.borrow_and_update().clone();
            if now.status == status && now.said {
                return true;
            }
            tokio::select! {
                changed = state.changed() => {
                    if changed.is_err() {
                        return false;
                    }
                }
                () = service.over.cancelled() => return false,
            }
        }
    }
}
