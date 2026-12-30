//! The inside, from the owner's drawing of December 2026. Which room is where, and the doors between them, are the owner's
//! memory; so are the sizes. How the operations room and the radio room look is from photos. Most furniture is made up.

use glam::Vec3;

use super::*;

/// The outer door, from and to along its wall, which is at `NOTCH_U`.
pub const DOOR: [f32; 2] = [1.7, 2.85];
/// The door from the mechanical room to the covered way out, from and to along the end wall.
pub const EXIT: [f32; 2] = [7.35, 8.45];

/// A doorway in one of those walls, with its door.
struct Way {
    id: &'static str,
    label: &'static str,
    /// Whether its wall runs along `v`, and so stands at one `u`.
    along_v: bool,
    at: f32,
    span: [f32; 2],
    /// Which side the door opens to: the greater or the lesser `u` or `v`.
    opens: f32,
    /// Whether it hangs at the greater end of the span.
    far_hinge: bool,
}

const WAYS: [Way; 22] = [
    Way {
        id: "eoc_office_front",
        label: "Front office door",
        along_v: true,
        at: 11.8,
        span: [5.7, 6.85],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_conference",
        label: "Conference room door",
        along_v: true,
        at: 8.55,
        span: [8.7, 9.7],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_conference_two",
        label: "Conference room door",
        along_v: true,
        at: 8.55,
        span: [12.7, 13.7],
        opens: 1.0,
        far_hinge: true,
    },
    Way {
        id: "eoc_noc",
        label: "Network operations center door",
        along_v: true,
        at: 8.55,
        span: [14.6, 15.72],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_operations",
        label: "Operations room door",
        along_v: false,
        at: 19.15,
        span: [7.12, 8.42],
        opens: 1.0,
        far_hinge: true,
    },
    Way {
        id: "eoc_policy",
        label: "Policy room door",
        along_v: false,
        at: 29.65,
        span: [3.13, 4.43],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_front",
        label: "Front door",
        along_v: false,
        at: 5.0,
        span: [10.5, 11.65],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_office_poplar",
        label: "Office door",
        along_v: true,
        at: 2.3,
        span: [5.45, 6.6],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_men",
        label: "Men's room door",
        along_v: false,
        at: 5.0,
        span: [8.75, 9.9],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_storage",
        label: "Storage door",
        along_v: false,
        at: 5.0,
        span: [13.0, 13.85],
        opens: 1.0,
        far_hinge: true,
    },
    Way {
        id: "eoc_women",
        label: "Women's room door",
        along_v: false,
        at: 5.0,
        span: [7.3, 8.4],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_booth",
        label: "Booth door",
        along_v: true,
        at: 8.55,
        span: [7.25, 8.25],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_office_lobby",
        label: "Office door",
        along_v: false,
        at: 7.0,
        span: [4.6, 5.7],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_kitchen_storage",
        label: "Kitchen storage door",
        along_v: false,
        at: 9.9,
        span: [0.8, 1.7],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_kitchen",
        label: "Kitchen door",
        along_v: true,
        at: 7.0,
        span: [10.5, 11.5],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_office_bath",
        label: "Bathroom door",
        along_v: false,
        at: 17.15,
        span: [0.8, 1.7],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_office_back",
        label: "Office door",
        along_v: true,
        at: 3.5,
        span: [12.17, 13.12],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_unisex",
        label: "Bathroom door",
        along_v: true,
        at: 7.0,
        span: [14.25, 15.15],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_shower",
        label: "Shower room door",
        along_v: true,
        at: 7.0,
        span: [17.2, 18.1],
        opens: -1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_calls",
        label: "Call center door",
        along_v: true,
        at: 8.55,
        span: [24.2, 25.15],
        opens: 1.0,
        far_hinge: true,
    },
    Way {
        id: "eoc_mechanical",
        label: "Mechanical room door",
        along_v: false,
        at: 28.85,
        span: [7.33, 8.43],
        opens: 1.0,
        far_hinge: false,
    },
    Way {
        id: "eoc_eoc_office",
        label: "EOC office door",
        along_v: true,
        at: 8.55,
        span: [25.45, 26.4],
        opens: 1.0,
        far_hinge: false,
    },
];

pub fn doors() -> Vec<Door> {
    let spot = |u: f32, v: f32| {
        let p = FRAME.at(u, v);
        Vec3::new(p.x, FLOOR, p.y)
    };
    let door = |id, label, hinge, along, into, width| Door {
        id,
        label,
        hinge,
        along,
        into,
        width,
        height: 2.13,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    };
    let mut all = vec![
        Door {
            mat: Mat::Metal,
            ..door(
                "eoc_entrance",
                "Emergency Operations Center door",
                spot(NOTCH_U - 0.12, DOOR[0] + 0.03),
                FRAME.v,
                -FRAME.u,
                DOOR[1] - DOOR[0] - 0.06,
            )
        },
        Door {
            mat: Mat::Metal,
            ..door(
                "eoc_exit",
                "Emergency exit",
                spot(EXIT[0] + 0.03, LONG - 0.06),
                FRAME.u,
                FRAME.v,
                EXIT[1] - EXIT[0] - 0.06,
            )
        },
    ];
    all.extend(WAYS.iter().map(|w| {
        let [from, to] = w.span;
        let (start, way) = if w.far_hinge {
            (to - 0.05, -1.0)
        } else {
            (from + 0.05, 1.0)
        };
        let (hinge, along, into) = if w.along_v {
            (spot(w.at, start), FRAME.v * way, FRAME.u * w.opens)
        } else {
            (spot(start, w.at), FRAME.u * way, FRAME.v * w.opens)
        };
        door(w.id, w.label, hinge, along, into, to - from - 0.1)
    }));
    all
}
