//! What the Activity page's filters offer: Modules, kinds, devices and sources. The one table of
//! what a source is called lives here; the window reads its labels from the options.

use serde::{Deserialize, Serialize};
use specta::Type;

use super::{Activity, Devices};

/// The sources a query can name, and what each reads as: `sync` is a row another device made, the
/// rest are what a record's `source` mark says (see `changelog::Source`).
pub const SOURCES: &[(&str, &str)] = &[
    ("widget", "Widget"),
    ("quick_add", "Quick add"),
    ("sync", "Via Sync"),
    ("automatic", "Automatic"),
];

/// A kind of row the filters can name.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityKind {
    /// The Module's id.
    pub module: String,
    /// The kind's name.
    pub kind: String,
    /// What the filter shows.
    pub label: String,
    /// Left out unless asked for.
    pub hidden: bool,
}

/// A device the filters can name.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityDevice {
    /// Its id.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The one showing this.
    pub this_device: bool,
}

/// A source the filters can name, and the word a row's tag shows for it.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivitySource {
    /// The value a query names.
    pub id: String,
    /// What the filter and the row's tag show.
    pub label: String,
}

/// What the filters offer.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct ActivityOptions {
    /// Modules that describe Activity, in order.
    pub modules: Vec<String>,
    /// Every kind, hidden ones too.
    pub kinds: Vec<ActivityKind>,
    /// This device and the paired ones.
    pub devices: Vec<ActivityDevice>,
    /// The sources.
    pub sources: Vec<ActivitySource>,
}

/// This device and the paired ones (`peers` as `(id, name)`), this one first.
pub fn device_list(
    this_id: &str,
    my_name: &str,
    peers: &[(String, String)],
) -> Vec<ActivityDevice> {
    let mut devices = vec![ActivityDevice {
        id: this_id.to_owned(),
        name: my_name.to_owned(),
        this_device: true,
    }];
    devices.extend(
        peers
            .iter()
            .filter(|(id, _)| id != this_id)
            .map(|(id, name)| ActivityDevice {
                id: id.clone(),
                name: name.clone(),
                this_device: false,
            }),
    );
    devices
}

/// What the filters offer, for the device `this_id` called `my_name` and its paired `peers`.
pub fn options(
    activity: &Activity,
    this_id: &str,
    my_name: &str,
    peers: &[(String, String)],
) -> ActivityOptions {
    ActivityOptions {
        modules: activity.modules().into_iter().map(str::to_owned).collect(),
        kinds: activity
            .kinds_by_module()
            .into_iter()
            .map(|(module, k)| ActivityKind {
                module: module.to_owned(),
                kind: k.name.to_owned(),
                label: k.label.to_owned(),
                hidden: k.hidden,
            })
            .collect(),
        devices: device_list(this_id, my_name, peers),
        sources: SOURCES
            .iter()
            .map(|(id, label)| ActivitySource {
                id: (*id).to_owned(),
                label: (*label).to_owned(),
            })
            .collect(),
    }
}

impl Devices {
    /// The names of this device and the paired ones (`peers` as `(id, name)`).
    pub fn of(this_id: &str, my_name: &str, peers: &[(String, String)]) -> Self {
        let this = (this_id.to_owned(), my_name.to_owned());
        Self::new(peers.iter().cloned().chain([this]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_device_comes_first_and_is_not_listed_twice_when_it_is_also_a_peer() {
        let peers = vec![
            ("b".to_owned(), "Phone".to_owned()),
            ("a".to_owned(), "stale".to_owned()),
        ];
        let list = device_list("a", "Mac", &peers);
        let names: Vec<_> = list
            .iter()
            .map(|d| (d.id.as_str(), d.name.as_str(), d.this_device))
            .collect();
        assert_eq!(names, [("a", "Mac", true), ("b", "Phone", false)]);
    }

    #[test]
    fn the_names_of_devices_put_this_one_last_so_its_own_name_wins() {
        let peers = vec![("a".to_owned(), "stale".to_owned())];
        assert_eq!(Devices::of("a", "Mac", &peers).name_of("a"), "Mac");
    }

    #[test]
    fn sources_are_offered_in_one_order_with_their_labels() {
        let ids: Vec<_> = SOURCES.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, ["widget", "quick_add", "sync", "automatic"]);
    }
}
