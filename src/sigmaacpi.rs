//! SigmaACPI - ACPI Power Management System
//!
//! Provides comprehensive ACPI power management SigmaOS-native component
//! Supports power events, battery management, and thermal control.

extern crate alloc;

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};

/// Power event type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerEvent {
    PowerButton,
    SleepButton,
    LidOpen,
    LidClose,
    Unknown,
}

/// Battery state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryState {
    Charging,
    Discharging,
    Full,
    Unknown,
}

/// Thermal state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalState {
    Normal,
    Warning,
    Critical,
    Unknown,
}

/// Battery information
#[derive(Debug, Clone)]
pub struct BatteryInfo {
    pub id: String,
    pub capacity: u32,
    pub remaining: u32,
    pub state: BatteryState,
    pub voltage: Option<u32>,
    pub temperature: Option<i32>,
}

impl BatteryInfo {
    pub fn new(id: String, capacity: u32) -> Self {
        Self {
            id,
            capacity,
            remaining: 0,
            state: BatteryState::Unknown,
            voltage: None,
            temperature: None,
        }
    }

    pub fn with_remaining(mut self, remaining: u32) -> Self {
        self.remaining = remaining;
        self
    }

    pub fn with_state(mut self, state: BatteryState) -> Self {
        self.state = state;
        self
    }

    pub fn with_voltage(mut self, voltage: u32) -> Self {
        self.voltage = Some(voltage);
        self
    }

    pub fn with_temperature(mut self, temp: i32) -> Self {
        self.temperature = Some(temp);
        self
    }

    pub fn percentage(&self) -> u32 {
        if self.capacity == 0 {
            0
        } else {
            self.remaining.saturating_mul(100) / self.capacity
        }
    }
}

/// Thermal zone
#[derive(Debug, Clone)]
pub struct ThermalZone {
    pub id: String,
    pub name: String,
    pub temperature: i32,
    pub trip_points: Vec<i32>,
    pub state: ThermalState,
}

impl ThermalZone {
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            temperature: 0,
            trip_points: Vec::new(),
            state: ThermalState::Normal,
        }
    }

    pub fn with_temperature(mut self, temp: i32) -> Self {
        self.temperature = temp;
        self
    }

    pub fn with_trip_points(mut self, points: Vec<i32>) -> Self {
        self.trip_points = points;
        self
    }

    pub fn update_state(&mut self) {
        if self.trip_points.is_empty() {
            self.state = ThermalState::Normal;
        } else if self.temperature >= self.trip_points[1] {
            self.state = ThermalState::Critical;
        } else if self.temperature >= self.trip_points[0] {
            self.state = ThermalState::Warning;
        } else {
            self.state = ThermalState::Normal;
        }
    }
}

/// ACPI manager
pub struct SigmaACPI {
    batteries: BTreeMap<String, BatteryInfo>,
    thermal_zones: BTreeMap<String, ThermalZone>,
    next_battery_id: u64,
    next_thermal_id: u64,
    ac_power: bool,
    lid_state: bool,
}

impl SigmaACPI {
    pub fn new() -> Self {
        Self {
            batteries: BTreeMap::new(),
            thermal_zones: BTreeMap::new(),
            next_battery_id: 1,
            next_thermal_id: 1,
            ac_power: true,
            lid_state: true,
        }
    }

    pub fn add_battery(&mut self, capacity: u32) -> String {
        let id = format!("battery-{}", self.next_battery_id);
        self.next_battery_id += 1;
        let battery = BatteryInfo::new(id.clone(), capacity);
        self.batteries.insert(id.clone(), battery);
        id
    }

    pub fn get_battery(&self, id: &str) -> Option<&BatteryInfo> {
        self.batteries.get(id)
    }

    pub fn get_battery_mut(&mut self, id: &str) -> Option<&mut BatteryInfo> {
        self.batteries.get_mut(id)
    }

    pub fn list_batteries(&self) -> Vec<&BatteryInfo> {
        self.batteries.values().collect()
    }

    pub fn remove_battery(&mut self, id: &str) -> bool {
        self.batteries.remove(id).is_some()
    }

    pub fn add_thermal_zone(&mut self, name: String) -> String {
        let id = format!("thermal-{}", self.next_thermal_id);
        self.next_thermal_id += 1;
        let zone = ThermalZone::new(id.clone(), name);
        self.thermal_zones.insert(id.clone(), zone);
        id
    }

    pub fn get_thermal_zone(&self, id: &str) -> Option<&ThermalZone> {
        self.thermal_zones.get(id)
    }

    pub fn get_thermal_zone_mut(&mut self, id: &str) -> Option<&mut ThermalZone> {
        self.thermal_zones.get_mut(id)
    }

    pub fn list_thermal_zones(&self) -> Vec<&ThermalZone> {
        self.thermal_zones.values().collect()
    }

    pub fn remove_thermal_zone(&mut self, id: &str) -> bool {
        self.thermal_zones.remove(id).is_some()
    }

    pub fn set_ac_power(&mut self, ac_power: bool) {
        self.ac_power = ac_power;
    }

    pub fn get_ac_power(&self) -> bool {
        self.ac_power
    }

    pub fn set_lid_state(&mut self, open: bool) {
        self.lid_state = open;
    }

    pub fn get_lid_state(&self) -> bool {
        self.lid_state
    }

    pub fn battery_count(&self) -> usize {
        self.batteries.len()
    }

    pub fn thermal_zone_count(&self) -> usize {
        self.thermal_zones.len()
    }

    /// Refresh battery, AC, and thermal state from Linux sysfs
    /// (`/sys/class/power_supply`, `/sys/class/thermal`). Returns the
    /// number of devices updated. Devices absent from sysfs are left
    /// untouched, so this is safe on desktops without batteries.
    pub fn refresh_from_sysfs(&mut self) -> usize {
        let mut updated = 0usize;

        // --- Power supplies -------------------------------------------------
        if let Ok(entries) = std::fs::read_dir("/sys/class/power_supply") {
            let mut ac_online: Option<bool> = None;
            for entry in entries.flatten() {
                let dir = entry.path();
                let name = entry.file_name().to_string_lossy().into_owned();
                let read = |f: &str| read_sysfs(&dir.join(f));

                match read("type").as_deref() {
                    Some("Battery") => {
                        let capacity: u32 =
                            read("capacity").and_then(|v| v.parse().ok()).unwrap_or(0);
                        let status = read("status").unwrap_or_default();
                        let state = match status.as_str() {
                            "Charging" => BatteryState::Charging,
                            "Discharging" => BatteryState::Discharging,
                            "Full" => BatteryState::Full,
                            _ => BatteryState::Unknown,
                        };
                        // voltage_now is microvolts; report millivolts.
                        let voltage = read("voltage_now")
                            .and_then(|v| v.parse::<u32>().ok())
                            .map(|uv| uv / 1000);
                        // temp is tenths of a degree Celsius.
                        let temperature = read("temp")
                            .and_then(|v| v.parse::<i32>().ok())
                            .map(|t| t / 10);

                        let bat = BatteryInfo {
                            id: name.clone(),
                            capacity: capacity.max(1),
                            remaining: capacity,
                            state,
                            voltage,
                            temperature,
                        };
                        self.batteries.insert(name.clone(), bat);
                        updated += 1;
                    }
                    Some("Mains") | Some("USB") => {
                        if let Some(v) = read("online").and_then(|v| v.parse::<u32>().ok()) {
                            ac_online = Some(v == 1);
                        }
                    }
                    _ => {}
                }
            }
            if let Some(online) = ac_online {
                self.ac_power = online;
            }
        }

        // --- Thermal zones --------------------------------------------------
        if let Ok(entries) = std::fs::read_dir("/sys/class/thermal") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !name.starts_with("thermal_zone") {
                    continue;
                }
                let dir = entry.path();
                let temp_mc: Option<i32> =
                    read_sysfs(&dir.join("temp")).and_then(|v| v.parse::<i32>().ok());
                let Some(temp_mc) = temp_mc else { continue };
                let zone_name = read_sysfs(&dir.join("type")).unwrap_or_else(|| name.clone());

                // Collect trip point temperatures (millidegC -> degC).
                let mut points: Vec<i32> = Vec::new();
                if let Ok(files) = std::fs::read_dir(&dir) {
                    for f in files.flatten() {
                        let fname = f.file_name().to_string_lossy().into_owned();
                        if fname.starts_with("trip_point_") && fname.ends_with("_temp") {
                            if let Ok(v) = std::fs::read_to_string(f.path()) {
                                if let Ok(mc) = v.trim().parse::<i32>() {
                                    points.push(mc / 1000);
                                }
                            }
                        }
                    }
                }
                points.sort_unstable();

                let zone = ThermalZone {
                    id: name.clone(),
                    name: zone_name,
                    temperature: temp_mc / 1000,
                    trip_points: points,
                    state: ThermalState::Normal,
                };
                self.thermal_zones.insert(name, zone);
                updated += 1;
            }
        }

        // Recompute thermal states after temperatures/trip points update.
        for zone in self.thermal_zones.values_mut() {
            zone.update_state();
        }

        updated
    }
}

/// Read a sysfs file and return its trimmed contents.
fn read_sysfs(path: &std::path::Path) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

impl Default for SigmaACPI {
    fn default() -> Self {
        Self::new()
    }
}

static SIGMAACPI_INSTANCE: std::sync::OnceLock<std::sync::Mutex<SigmaACPI>> =
    std::sync::OnceLock::new();

pub fn init_sigmaacpi() {
    let _ = SIGMAACPI_INSTANCE.set(std::sync::Mutex::new(SigmaACPI::new()));
}

pub fn get_sigmaacpi() -> std::sync::MutexGuard<'static, SigmaACPI> {
    SIGMAACPI_INSTANCE
        .get()
        .expect("SigmaACPI not initialized")
        .lock()
        .expect("SigmaACPI lock poisoned")
}

pub fn add_battery(capacity: u32) -> String {
    get_sigmaacpi().add_battery(capacity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_battery_info_creation() {
        let battery = BatteryInfo::new("battery-1".to_string(), 5000);
        assert_eq!(battery.id, "battery-1");
        assert_eq!(battery.capacity, 5000);
        assert_eq!(battery.remaining, 0);
    }

    #[test]
    fn test_battery_builder() {
        let battery = BatteryInfo::new("battery-1".to_string(), 5000)
            .with_remaining(2500)
            .with_state(BatteryState::Charging)
            .with_voltage(12000)
            .with_temperature(30);

        assert_eq!(battery.remaining, 2500);
        assert_eq!(battery.state, BatteryState::Charging);
        assert_eq!(battery.voltage, Some(12000));
        assert_eq!(battery.temperature, Some(30));
    }

    #[test]
    fn test_battery_percentage() {
        let battery = BatteryInfo::new("battery-1".to_string(), 5000).with_remaining(2500);
        assert_eq!(battery.percentage(), 50);
    }

    #[test]
    fn test_thermal_zone_creation() {
        let zone = ThermalZone::new("thermal-1".to_string(), "CPU".to_string());
        assert_eq!(zone.id, "thermal-1");
        assert_eq!(zone.name, "CPU");
        assert_eq!(zone.temperature, 0);
    }

    #[test]
    fn test_thermal_zone_state() {
        let mut zone = ThermalZone::new("thermal-1".to_string(), "CPU".to_string())
            .with_temperature(50)
            .with_trip_points(vec![60, 80]);

        zone.update_state();
        assert_eq!(zone.state, ThermalState::Normal);

        zone.temperature = 65;
        zone.update_state();
        assert_eq!(zone.state, ThermalState::Warning);

        zone.temperature = 85;
        zone.update_state();
        assert_eq!(zone.state, ThermalState::Critical);
    }

    #[test]
    fn test_acpi_manager() {
        let manager = SigmaACPI::new();
        assert_eq!(manager.battery_count(), 0);
        assert_eq!(manager.thermal_zone_count(), 0);
        assert!(manager.get_ac_power());
    }

    #[test]
    fn test_add_battery() {
        let mut manager = SigmaACPI::new();
        let id = manager.add_battery(5000);
        assert_eq!(id, "battery-1");
        assert_eq!(manager.battery_count(), 1);
    }

    #[test]
    fn test_add_thermal_zone() {
        let mut manager = SigmaACPI::new();
        let id = manager.add_thermal_zone("CPU".to_string());
        assert_eq!(id, "thermal-1");
        assert_eq!(manager.thermal_zone_count(), 1);
    }

    #[test]
    fn test_ac_power_control() {
        let mut manager = SigmaACPI::new();
        assert!(manager.get_ac_power());

        manager.set_ac_power(false);
        assert!(!manager.get_ac_power());
    }

    #[test]
    fn test_lid_state_control() {
        let mut manager = SigmaACPI::new();
        assert!(manager.get_lid_state());

        manager.set_lid_state(false);
        assert!(!manager.get_lid_state());
    }

    #[test]
    fn test_global_instance() {
        init_sigmaacpi();
        let before = get_sigmaacpi().battery_count();

        {
            let mut manager_mut = get_sigmaacpi();
            manager_mut.add_battery(6000);
        }

        assert_eq!(get_sigmaacpi().battery_count(), before + 1);
    }

    #[test]
    fn test_add_battery_convenience() {
        init_sigmaacpi();
        let before = get_sigmaacpi().battery_count();
        let id = add_battery(7000);
        assert_eq!(id, format!("battery-{}", before + 1));

        let manager = get_sigmaacpi();
        assert!(manager.get_battery(&id).is_some());
    }
}
