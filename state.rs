use chrono::Utc;
use std::collections::VecDeque;

#[allow(dead_code)]
pub struct MockState {
    pub hostname: String,
    pub is_commissioned: bool,
    pub alarm_active: bool,
    pub service_mode: bool,
    pub power_source: String,
    pub battery_pct: u16,
    pub voltage: f64,
    pub signal_strength: u16,
    pub rssi: i32,
    pub cpu_temp: f64,
    pub ram_usage: f64,
    pub ram_used: f64,
    pub ram_free: f64,
    pub disk_usage: f64,
    pub disk_used: f64,
    pub disk_total: f64,
    pub disk_free: f64,
    pub ups_voltage: f64,
    pub ups_capacity: u16,
    pub last_rotation_time: String,
    pub recent_events: Vec<String>,
    pub fan_pwm: u16,
    pub light_pwm: u16,
    pub tilt: f64,
    pub battery_history: VecDeque<f32>,
    pub rssi_history: VecDeque<f32>,
}

impl Default for MockState {
    fn default() -> Self {
        let mut init_batt = VecDeque::new();
        let mut init_rssi = VecDeque::new();
        for _ in 0..50 {
            init_batt.push_back(85.0);
            init_rssi.push_back(-65.0);
        }

        Self {
            hostname: "mock-rpi-01".to_string(),
            is_commissioned: true,
            alarm_active: false,
            service_mode: false,
            power_source: "battery".to_string(),
            battery_pct: 85,
            voltage: 12.4,
            signal_strength: 72,
            rssi: -65,
            cpu_temp: 45.2,
            ram_usage: 42.0,
            ram_used: 3.3,
            ram_free: 4.7,
            disk_usage: 65.0,
            disk_used: 20.8,
            disk_total: 32.0,
            disk_free: 11.2,
            ups_voltage: 13.1,
            ups_capacity: 100,
            last_rotation_time: "2023-10-25 14:30:00".to_string(),
            recent_events: vec![
                format!("[{}] [system] Iced GUI Felület elindítva", Utc::now().format("%H:%M:%S")),
            ],
            fan_pwm: 30,
            light_pwm: 10,
            tilt: 2.5,
            battery_history: init_batt,
            rssi_history: init_rssi,
        }
    }
}

impl MockState {
    /// Szimulációs léptetés és adatfrissítés (Mock logika)
    pub fn tick(&mut self, time: f64) {
        self.cpu_temp = 45.0 + time.sin() * 2.5;
        self.voltage = 12.4 + (time * 0.5).cos() * 0.15;
        self.ram_usage = 42.0 + (time * 0.2).sin() * 5.0;
        self.tilt = 2.5 + (time * 0.8).cos() * 0.2;

        self.battery_pct = (85.0 + (time * 0.1).sin() * 15.0).clamp(0.0, 100.0) as u16;
        self.battery_history.push_back(self.battery_pct as f32);
        if self.battery_history.len() > 50 { self.battery_history.pop_front(); }

        self.rssi = -75 + ((time * 0.1).cos() * 25.0) as i32;
        self.signal_strength = ((self.rssi + 105) * 2).clamp(0, 100) as u16;
        self.rssi_history.push_back(self.rssi as f32);
        if self.rssi_history.len() > 50 { self.rssi_history.pop_front(); }

        if time as u64 % 15 == 0 && (time * 10.0).fract() < 0.1 {
            let event = format!("[{}] [telemetry] Új mérési adatcsomag", Utc::now().format("%H:%M:%S"));
            if self.recent_events.last() != Some(&event) {
                self.recent_events.push(event);
                if self.recent_events.len() > 50 { self.recent_events.remove(0); }
            }
        }
    }
}