//! Known LaserJets (step 708): what each speaks and its quirks, matched on
//! the Device ID's model name. The table grows with test reports; a model
//! that is not in it is still used through what its Device ID says.

/// How a printer takes pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    /// PCL 5e and PCL 6, with PJL: Neo's own writer (709).
    Pcl,
    /// PCL 6 (PCL XL) only, no PCL 5e.
    PclXl,
    /// Host-based ("GDI", ZjStream): HP's firmware file must be sent at
    /// plug-in; Neo asks for it and never ships it.
    HostBased,
    /// Driverless only (PWG raster, URF, PCLm over IPP or IPP over USB):
    /// IPP Everywhere, step 241.
    Driverless,
}

#[derive(Clone, Copy, Debug)]
pub struct Model {
    /// Matched as a part of the Device ID's model name.
    pub name: &'static str,
    pub takes: Takes,
    pub duplex: bool,
    pub scanner: bool,
}

pub const MODELS: &[Model] = &[
    // The owner's printer (step 751): first on the test list.
    Model { name: "MFP M139", takes: Takes::Driverless, duplex: false, scanner: true },
    Model { name: "MFP M140", takes: Takes::Driverless, duplex: false, scanner: true },
    Model { name: "MFP M141", takes: Takes::Driverless, duplex: false, scanner: true },
    Model { name: "MFP M142", takes: Takes::Driverless, duplex: false, scanner: true },
    Model { name: "LaserJet 1018", takes: Takes::HostBased, duplex: false, scanner: false },
    Model { name: "LaserJet 1020", takes: Takes::HostBased, duplex: false, scanner: false },
    Model { name: "LaserJet 1022", takes: Takes::Pcl, duplex: false, scanner: false },
    Model { name: "LaserJet P1005", takes: Takes::HostBased, duplex: false, scanner: false },
    Model { name: "LaserJet P1006", takes: Takes::HostBased, duplex: false, scanner: false },
    Model { name: "LaserJet P1102", takes: Takes::HostBased, duplex: false, scanner: false },
    Model { name: "LaserJet Professional P1102", takes: Takes::HostBased, duplex: false, scanner: false },
    Model { name: "LaserJet 1010", takes: Takes::Pcl, duplex: false, scanner: false },
    Model { name: "LaserJet 1320", takes: Takes::Pcl, duplex: true, scanner: false },
    Model { name: "LaserJet P2015", takes: Takes::Pcl, duplex: true, scanner: false },
    Model { name: "LaserJet P2055", takes: Takes::Pcl, duplex: true, scanner: false },
    Model { name: "LaserJet M1132", takes: Takes::HostBased, duplex: false, scanner: true },
    Model { name: "LaserJet Pro M404", takes: Takes::Pcl, duplex: true, scanner: false },
    Model { name: "LaserJet Pro M402", takes: Takes::Pcl, duplex: true, scanner: false },
    Model { name: "LaserJet Pro MFP M428", takes: Takes::Pcl, duplex: true, scanner: true },
    Model { name: "LaserJet Pro M15", takes: Takes::Driverless, duplex: false, scanner: false },
];

/// The table's entry for a Device ID model name (the longest match).
pub fn find(model: &str) -> Option<&'static Model> {
    MODELS.iter().filter(|k| contains_ci(model, k.name)).max_by_key(|k| k.name.len())
}

/// What a printer takes, from the table or else from its Device ID.
pub fn takes(id: &super::DeviceId) -> Takes {
    if let Some(m) = find(id.model) {
        return m.takes;
    }
    if id.speaks("PCL") || id.speaks("PCL5") || id.speaks("PCL5E") {
        Takes::Pcl
    } else if id.speaks("PCLXL") || id.speaks("PCL6") {
        Takes::PclXl
    } else if id.speaks("ZJS") || id.speaks("ZJSTREAM") || id.speaks("GDI") {
        Takes::HostBased
    } else {
        Takes::Driverless
    }
}

fn contains_ci(hay: &str, needle: &str) -> bool {
    let (h, n) = (hay.as_bytes(), needle.as_bytes());
    n.len() <= h.len() && h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
}
