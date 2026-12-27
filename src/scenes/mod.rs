use crate::Frame;

mod currents;
mod geometry;
mod space;

/// Built-in scenes and their gallery order.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scene {
    #[default]
    Silk,
    Umbra,
    Medusa,
    Trefoil,
    Voyage,
    Bloom,
    Dunes,
    Prism,
    Fireflies,
    Echo,
}

impl Scene {
    pub const ALL: [Self; 10] = [
        Self::Silk,
        Self::Umbra,
        Self::Medusa,
        Self::Trefoil,
        Self::Voyage,
        Self::Bloom,
        Self::Dunes,
        Self::Prism,
        Self::Fireflies,
        Self::Echo,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Silk => "Silk",
            Self::Umbra => "Umbra",
            Self::Medusa => "Medusa",
            Self::Trefoil => "Trefoil",
            Self::Voyage => "Voyage",
            Self::Bloom => "Bloom",
            Self::Dunes => "Dunes",
            Self::Prism => "Prism",
            Self::Fireflies => "Fireflies",
            Self::Echo => "Echo",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Silk => "Fine threads caught in a crosscurrent",
            Self::Umbra => "Stardust bending around a dark center",
            Self::Medusa => "A bioluminescent jellyfish in open water",
            Self::Trefoil => "A rotating knot of copper filaments",
            Self::Voyage => "A quiet flight through a field of stars",
            Self::Bloom => "Seeds unfolding in a golden spiral",
            Self::Dunes => "A shifting landscape drawn in contours",
            Self::Prism => "Nested frames turning through space",
            Self::Fireflies => "Swarms of light riding invisible currents",
            Self::Echo => "A pendulum tracing patterns in light",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|s| s.name().eq_ignore_ascii_case(name))
    }

    pub(crate) fn widescreen(self) -> bool {
        matches!(
            self,
            Self::Silk | Self::Dunes | Self::Medusa | Self::Umbra | Self::Fireflies
        )
    }

    pub(crate) fn paint(self, f: &mut Frame, t: f32) {
        match self {
            Self::Silk => currents::silk(f, t),
            Self::Umbra => space::umbra(f, t),
            Self::Medusa => currents::medusa(f, t),
            Self::Trefoil => geometry::trefoil(f, t),
            Self::Voyage => space::voyage(f, t),
            Self::Bloom => geometry::bloom(f, t),
            Self::Dunes => currents::dunes(f, t),
            Self::Prism => geometry::prism(f, t),
            Self::Fireflies => currents::fireflies(f, t),
            Self::Echo => geometry::echo(f, t),
        }
    }
}
