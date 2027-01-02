/// Что в этот миг происходит в игре.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scene {
    /// предел кадров из настроек: 0 это 30, 1 это 60, 2 нет
    pub frame_limit: f64,
    /// регулятор или слабое устройство просят показывать каждый второй кадр
    pub is_half_rate: bool,
    /// город открыт и игрок никуда не переносится
    pub is_open: bool,
    pub is_map_open: bool,
    pub is_on_battery: bool,
    /// игрок: x, y, высота глаз, поворот, наклон
    pub pose: [f64; 5],
}

/// Когда рисовать кадр: частота экрана, бездействие игрока, питание от батареи.
#[derive(Clone, Copy, Debug, Default)]
pub struct FramePacing {
    is_idle: bool,
    last_activity_at: f64,
    last_pose: [f64; 2],
    previous_call_at: f64,
    frames_90_hz: u32,
    frames_faster: u32,
}

impl FramePacing {
    /// Игрок тронул управление.
    pub fn touch(&mut self, now: f64) {
        self.last_activity_at = now;
    }

    /// Рисуют реже обычного: замеры в это время ничего не значат.
    pub fn is_idle(&self) -> bool {
        self.is_idle
    }

    pub fn is_90_hz(&self) -> bool {
        self.frames_90_hz > 20 && self.frames_90_hz > self.frames_faster * 4
    }

    /// Считает вызовы на экранах 90 Гц и быстрее.
    pub fn count_display_rate(&mut self, now: f64) {
        let interval = now - self.previous_call_at;
        self.previous_call_at = now;
        if interval > 10. && interval < 12.5 {
            self.frames_90_hz += 1;
        } else if interval > 4. && interval <= 10. {
            self.frames_faster += 1;
        }
    }

    /// Ещё рано: этот кадр пропустить. since: миллисекунд с прошлого.
    pub fn is_too_early(&mut self, now: f64, since: f64, scene: &Scene) -> bool {
        let is_slow = scene.is_half_rate;
        let limit = match scene.frame_limit {
            limit if limit >= 2. && !is_slow => 0.,
            limit if limit > 0. && !is_slow => 9.5,
            _ => 28.,
        };
        since < limit || since < self.shortest_interval(now, scene)
    }

    /// На карте и без движения рисовать чаще незачем.
    fn shortest_interval(&mut self, now: f64, scene: &Scene) -> f64 {
        self.is_idle = false;
        if !scene.is_open {
            return 0.;
        }
        if scene.is_map_open {
            self.is_idle = true;
            return 180.;
        }
        let [x, y, height, yaw, pitch] = scene.pose;
        let pose = [x + height * 3. + yaw * 9., y + pitch * 9.];
        if (pose[0] - self.last_pose[0]).abs() + (pose[1] - self.last_pose[1]).abs() > 0.02 {
            self.last_pose = pose;
            self.last_activity_at = now;
        }
        self.is_idle = scene.is_on_battery && now - self.last_activity_at > 20000.;
        if self.is_idle { 28. } else { 0. }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WALK: Scene =
        Scene { frame_limit: 2., is_half_rate: false, is_open: true, is_map_open: false, is_on_battery: false, pose: [0.; 5] };

    #[test]
    fn is_too_early_frame_limit_keeps_interval() {
        // Arrange
        let mut pacing = FramePacing::default();
        let limits = [0., 1., 2.].map(|frame_limit| Scene { frame_limit, ..WALK });

        // Act
        let after_16 = limits.map(|scene| pacing.is_too_early(100., 16.7, &scene));
        let after_8 = limits.map(|scene| pacing.is_too_early(100., 8.3, &scene));

        // Assert
        assert_eq!((after_16, after_8), ([true, false, false], [true, true, false]));
    }

    #[test]
    fn is_too_early_still_player_on_battery_rests_until_touch() {
        // Arrange
        let mut pacing = FramePacing::default();
        let scene = Scene { is_on_battery: true, ..WALK };
        pacing.touch(1000.);

        // Act
        let rests = pacing.is_too_early(21_001., 16.7, &scene);
        pacing.touch(21_010.);
        let rests_after_touch = pacing.is_too_early(21_020., 16.7, &scene);

        // Assert
        assert!(rests && !rests_after_touch);
    }
}
