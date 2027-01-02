use render::sky::WeatherKind;
use render::time_of_day::TimeOfDay;
use serde_json::Value;

/// Где игрок в начале.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StartPlace {
    pub x: f64,
    pub y: f64,
    /// куда смотрит, градусы от севера по часовой
    pub heading: f64,
    /// наклон взгляда, градусы, вверх больше нуля
    pub tilt: f64,
    /// висеть на такой высоте; None: стоять на земле
    pub height: Option<f64>,
}

/// Что на экране сразу после запуска.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstPage {
    /// приборы и меню спрятаны
    Bare,
    Start,
    Game,
    Menu,
    Map,
    Graphics,
}

impl FirstPage {
    fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "none" => Self::Bare,
            "start" => Self::Start,
            "game" => Self::Game,
            "menu" => Self::Menu,
            "map" => Self::Map,
            "graphics" => Self::Graphics,
            _ => return None,
        })
    }
}

/// С чем запустили игру. Имена полей адреса страницы те же, что у старой игры.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaunchOptions {
    /// `at=восток,север,поворот,высота,наклон`
    pub place: Option<StartPlace>,
    /// `t`
    pub time: Option<TimeOfDay>,
    pub weather: Option<WeatherKind>,
    /// `q`: уровень от 0 до 3; None: подбирает игра
    pub quality: Option<usize>,
    /// `gs`: настройки графики, `{"fov":1.2}`; `gs=1` и прочее мимо правил пропускается
    pub settings: Vec<(String, f64)>,
    /// `effects=full`: облака, свечение, блики и отражения включены сразу
    pub has_full_effects: bool,
    /// `fix`: чёткость не подбирать
    pub is_quality_fixed: bool,
    /// `battle`
    pub is_battle: bool,
    /// `bench`
    pub is_bench: bool,
    /// `server`: адрес, а пусто значит играть одному
    pub server: Option<String>,
    /// `fl`: сразу наводнение
    pub is_flooded: bool,
    /// `b`: Дворцовый мост разведён
    pub is_bridge_raised: bool,
    /// `m=boat`
    pub is_in_boat: bool,
    /// без звука
    pub is_muted: bool,
    /// `--screen`; None: начальный экран, а в съёмке и замере пусто
    pub first_page: Option<FirstPage>,
    /// зерно случая: с одним и тем же улицы живут одинаково
    pub seed: Option<u32>,
}

fn numbers(text: &str) -> Vec<f64> {
    text.split(',').map(|part| part.trim().parse().unwrap_or(f64::NAN)).collect()
}

/// Время суток по часам или по имени.
pub fn time_from(text: &str) -> Option<TimeOfDay> {
    if let Some(time) = TimeOfDay::from_key(text) {
        return Some(time);
    }
    let hours = match text.split_once(':') {
        Some((hours, minutes)) => hours.parse::<f64>().ok()? + minutes.parse::<f64>().ok()? / 60.,
        None => text.parse().ok()?,
    };
    (0. ..=24.).contains(&hours).then_some(match hours {
        5. ..9. => TimeOfDay::Dawn,
        9. ..18. => TimeOfDay::Day,
        18. ..22. => TimeOfDay::Dusk,
        _ => TimeOfDay::Night,
    })
}

fn decode_percents(text: &str) -> String {
    let mut bytes = vec![];
    let mut rest = text.as_bytes();
    while let [first, tail @ ..] = rest {
        let code = (*first == b'%').then(|| tail.get(..2)).flatten().and_then(|digits| std::str::from_utf8(digits).ok());
        if let Some(byte) = code.and_then(|digits| u8::from_str_radix(digits, 16).ok()) {
            bytes.push(byte);
            rest = &tail[2..];
        } else {
            bytes.push(if *first == b'+' { b' ' } else { *first });
            rest = tail;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

impl LaunchOptions {
    /// Из адреса страницы, с вопросительным знаком или без.
    pub fn from_query(query: &str) -> Self {
        let mut options = Self::default();
        for pair in query.trim_start_matches('?').split('&').filter(|pair| !pair.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            options.take(key, &decode_percents(value));
        }
        options
    }

    /// Одно поле адреса. Незнакомое и негодное пропускает.
    fn take(&mut self, key: &str, value: &str) {
        match key {
            "at" => self.place = Self::place_from(&numbers(value)),
            "t" => self.time = TimeOfDay::from_key(value),
            "weather" => self.weather = WeatherKind::from_key(value),
            "q" => self.quality = value.parse().ok().filter(|level| *level < render::settings::LEVELS),
            "gs" => self.settings = settings_from(value),
            "effects" => self.has_full_effects = value == "full",
            "fix" => self.is_quality_fixed = !value.is_empty(),
            "battle" => self.is_battle = true,
            "bench" => self.is_bench = true,
            "server" => self.server = Some(value.to_owned()),
            "fl" => self.is_flooded = !value.is_empty(),
            "b" => self.is_bridge_raised = !value.is_empty(),
            "m" => self.is_in_boat = value == "boat",
            _ => {}
        }
    }

    fn place_from(at: &[f64]) -> Option<StartPlace> {
        let [x, y, ..] = *at else { return None };
        let more = |index: usize| at.get(index).copied().filter(|number| number.is_finite()).unwrap_or(0.);
        let height = Some(more(3)).filter(|height| *height != 0.);
        (x.is_finite() && y.is_finite()).then(|| StartPlace { x, y, heading: more(2), tilt: more(4), height })
    }
}

pub fn settings_from(text: &str) -> Vec<(String, f64)> {
    let Ok(Value::Object(fields)) = serde_json::from_str(text) else { return vec![] };
    fields.into_iter().filter_map(|(key, value)| Some((key, value.as_f64()?))).collect()
}

/// Что сделала строка запуска.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Command {
    pub options: LaunchOptions,
    /// снять кадр в этот файл и выйти
    pub shot: Option<String>,
    /// `--frames`: сколько кадров нарисовать после загрузки перед снимком
    pub frames: Option<u32>,
    /// `--press`: что нажать по очереди перед снимком, каждую секунду
    pub keys: Vec<String>,
    /// размер картинки или окна
    pub size: Option<(u32, u32)>,
    /// `--hidden`: замер без окна
    pub is_hidden: bool,
    /// `--files`: папка с data, models и sounds
    pub files: Option<String>,
    pub is_help: bool,
}

pub const HELP: &str = "Петербург

  --at восток,север[,высота]   где начать, метры; с высотой камера висит в воздухе
  --look поворот[,наклон]      куда смотреть, градусы: 0 север, 90 восток
  --time часы                  от 0 до 24 или dawn day dusk autumn white night winter frost
  --weather погода             clear cloud rain storm snow aurora
  --quality уровень            от 0 до 3; без него игра подбирает сама
  --settings '{\"fov\":1.2}'     настройки графики по именам
  --effects full               облака, свечение, блики и отражения сразу включены
  --flood  --bridge  --boat    наводнение, разведённый мост, катер
  --battle                     королевская битва
  --server адрес               ws://... или пусто: играть одному
  --mute                       без звука
  --screen страница            что открыть сразу: none start game menu map graphics
  --seed число                 одинаковый случай от запуска к запуску
  --size ШxВ                   размер картинки или окна
  --shot файл.png              снять кадр без окна и выйти
  --frames число               сколько кадров нарисовать перед снимком
  --press KeyF,Tab             что нажать по очереди перед снимком, раз в секунду
  --bench                      минутный проезд; в конце строка JSON
  --hidden                     замер без окна
  --files папка                где лежат data, models и sounds
  --query 'at=52,-60&q=2'      те же поля, что в адресе страницы";

impl Command {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut command = Self::default();
        let mut look = None;
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let name = flag.strip_prefix("--").ok_or_else(|| format!("Не понимаю «{flag}», есть --help"))?;
            let (name, inline) = name.split_once('=').map_or((name, None), |(name, value)| (name, Some(value.to_owned())));
            let mut value = || inline.clone().or_else(|| args.next()).ok_or_else(|| format!("У --{name} нет значения"));
            let options = &mut command.options;
            match name {
                "help" => command.is_help = true,
                "at" => {
                    let text = value()?;
                    let place = match numbers(&text)[..] {
                        [x, y] => StartPlace { x, y, heading: 0., tilt: 0., height: None },
                        [x, y, height] => StartPlace { x, y, heading: 0., tilt: 0., height: Some(height) },
                        _ => return Err(format!("--at {text}: нужно восток,север[,высота]")),
                    };
                    let is_whole = place.x.is_finite() && place.y.is_finite() && place.height.is_none_or(f64::is_finite);
                    options.place = Some(is_whole.then_some(place).ok_or_else(|| format!("--at {text}: нужны числа"))?);
                }
                "look" => {
                    let text = value()?;
                    look = Some(match numbers(&text)[..] {
                        [heading] if heading.is_finite() => [heading, 0.],
                        [heading, tilt] if heading.is_finite() && tilt.is_finite() => [heading, tilt],
                        _ => return Err(format!("--look {text}: нужно поворот[,наклон]")),
                    });
                }
                "time" => {
                    let text = value()?;
                    options.time = Some(time_from(&text).ok_or_else(|| format!("--time {text}: такого времени нет"))?);
                }
                "weather" => {
                    let text = value()?;
                    options.weather = Some(WeatherKind::from_key(&text).ok_or_else(|| format!("--weather {text}: такой погоды нет"))?);
                }
                "quality" => {
                    let text = value()?;
                    let level = text.parse().ok().filter(|level| *level < render::settings::LEVELS);
                    options.quality = Some(level.ok_or_else(|| format!("--quality {text}: бывает от 0 до 3"))?);
                }
                "settings" => options.settings = settings_from(&value()?),
                "effects" => options.has_full_effects = value()? == "full",
                "flood" => options.is_flooded = true,
                "bridge" => options.is_bridge_raised = true,
                "boat" => options.is_in_boat = true,
                "battle" => options.is_battle = true,
                "bench" => options.is_bench = true,
                "server" => options.server = Some(value()?),
                "mute" => options.is_muted = true,
                "screen" => {
                    let text = value()?;
                    options.first_page = Some(FirstPage::from_key(&text).ok_or_else(|| format!("--screen {text}: такой страницы нет"))?);
                }
                "seed" => options.seed = Some(value()?.parse().map_err(|_| "--seed: нужно целое число".to_owned())?),
                "query" => {
                    for pair in value()?.trim_start_matches('?').split('&') {
                        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                        options.take(key, &decode_percents(value));
                    }
                }
                "size" => {
                    let text = value()?;
                    let size =
                        text.split_once(['x', 'х', '*']).and_then(|(width, height)| Some((width.parse().ok()?, height.parse().ok()?)));
                    let size = size.filter(|&(width, height): &(u32, u32)| (16..=8192).contains(&width) && (16..=8192).contains(&height));
                    command.size = Some(size.ok_or_else(|| format!("--size {text}: нужно как 1280x720"))?);
                }
                "shot" => command.shot = Some(value()?),
                "frames" => command.frames = Some(value()?.parse().map_err(|_| "--frames: нужно целое число".to_owned())?),
                "press" => command.keys = value()?.split(',').map(str::to_owned).collect(),
                "hidden" => command.is_hidden = true,
                "files" => command.files = Some(value()?),
                _ => return Err(format!("Не понимаю --{name}, есть --help")),
            }
        }
        if let Some([heading, tilt]) = look {
            let crate::viewpoints::Viewpoint { x, y, .. } = crate::viewpoints::START;
            let place = command.options.place.get_or_insert(StartPlace { x, y, heading, tilt, height: None });
            (place.heading, place.tilt) = (heading, tilt);
        }
        Ok(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &[&str]) -> Result<Command, String> {
        Command::parse(line.iter().map(|&word| word.to_owned()))
    }

    #[test]
    fn parse_shot_line_reads_every_part() {
        // Act
        let line = ["--shot", "a.png", "--at", "52,-60", "--look=318,-5", "--time", "14:30", "--weather", "rain", "--size", "1280x720"];
        let command = parse(&line).expect("строка верная");

        // Assert
        let place = StartPlace { x: 52., y: -60., heading: 318., tilt: -5., height: None };
        assert_eq!(command.options.place, Some(place));
        assert_eq!((command.options.time, command.options.weather), (Some(TimeOfDay::Day), Some(WeatherKind::Rain)));
        assert_eq!((command.shot.as_deref(), command.size), (Some("a.png"), Some((1280, 720))));
    }

    #[test]
    fn parse_look_without_place_keeps_usual_start() {
        // Act
        let place = parse(&["--look", "90"]).expect("строка верная").options.place.expect("место есть");

        // Assert
        assert_eq!((place.x, place.y, place.heading), (crate::viewpoints::START.x, crate::viewpoints::START.y, 90.));
    }

    #[test]
    fn parse_wrong_values_explains() {
        for line in [["--at", "52"], ["--at", "x,1"], ["--time", "25"], ["--weather", "град"], ["--quality", "4"], ["--size", "8"]] {
            // Act
            let reason = parse(&line).expect_err("такое не принимают");

            // Assert
            assert!(reason.contains(line[0]), "{reason}");
        }
    }

    #[test]
    fn from_query_old_link_opens_same_place() {
        // Act
        let options = LaunchOptions::from_query("?at=10.5,-20,90,35,-12&t=night&q=3&gs=%7B%22fov%22%3A1.2%7D&fl=1&car=0");

        // Assert
        assert_eq!(options.place, Some(StartPlace { x: 10.5, y: -20., heading: 90., tilt: -12., height: Some(35.) }));
        assert_eq!((options.time, options.quality, options.is_flooded), (Some(TimeOfDay::Night), Some(3), true));
        assert_eq!(options.settings, [("fov".to_owned(), 1.2)]);
    }
}
