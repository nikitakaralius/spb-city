//! Тот же граф на настоящем Web Audio.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::ops::Deref;
use std::rc::Rc;

use js_sys::{Array, Float32Array, Object, Reflect};
use shared::random::Random;
use wasm_bindgen::prelude::{Closure, JsCast, JsValue, UnwrapThrowExt};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{
    AnalyserNode, AudioBuffer, AudioContext, AudioContextState, AudioNode, AudioParam, AudioScheduledSourceNode, AudioWorkletNode,
    AudioWorkletNodeOptions, BaseAudioContext, BiquadFilterType, Blob, BlobPropertyBag, OscillatorType, Url, console,
};

use super::{Compressor, Filter, FilterKind, Gain, Motor, MotorCycles, Oscillator, Panner, Press, Source, Wave};
use crate::files::Pending;

/// Собран из `client/src/car/engine-processor.ts`: `node game/tools/sound-motor.ts`.
const MOTOR: &str = include_str!("motor.js");

/// Браузер ругается на команду вроде «отключи неподключённое». Играть это не мешает.
fn let_go<Value>(_: Result<Value, JsValue>) {}

fn watch(promise: Result<js_sys::Promise, JsValue>) {
    spawn_local(async move {
        if let Ok(promise) = promise
            && let Err(error) = JsFuture::from(promise).await
        {
            console::warn_2(&"Звук:".into(), &error);
        }
    });
}

/// Запись в памяти браузера.
#[derive(Clone, Debug)]
pub struct Buffer {
    name: Rc<str>,
    samples: AudioBuffer,
}

impl Buffer {
    pub(crate) fn new(name: &str, samples: AudioBuffer) -> Self {
        Self { name: name.into(), samples }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn duration(&self) -> f64 {
        self.samples.duration()
    }

    pub fn frames(&self) -> usize {
        self.samples.length() as usize
    }

    pub fn rate(&self) -> f64 {
        f64::from(self.samples.sample_rate())
    }

    pub fn channels(&self) -> usize {
        self.samples.number_of_channels() as usize
    }

    pub fn channel(&self, index: usize) -> Cow<'_, [f32]> {
        Cow::Owned(self.samples.get_channel_data(index as u32).unwrap_throw())
    }
}

/// Звук целиком: создаёт узлы и знает своё время.
#[derive(Clone)]
pub struct Context {
    base: BaseAudioContext,
    speakers: Option<AudioContext>,
    outlet: Node,
    motor: Rc<OnceCell<Pending<()>>>,
}

async fn load_motor(base: BaseAudioContext) -> Result<(), JsValue> {
    let kind = BlobPropertyBag::new();
    kind.set_type("text/javascript");
    let link = Url::create_object_url_with_blob(&Blob::new_with_str_sequence_and_options(&Array::of1(&MOTOR.into()), &kind)?)?;
    let loading = base.audio_worklet()?.add_module(&link)?;
    let answer = JsFuture::from(loading).await;
    Url::revoke_object_url(&link)?;
    answer.map(drop)
}

/// На айфоне иначе звук молчит при выключенном звонке.
fn play_through_silence() {
    let Some(window) = web_sys::window() else { return };
    if let Ok(session) = Reflect::get(&window.navigator(), &"audioSession".into())
        && session.is_object()
    {
        let_go(Reflect::set(&session, &"type".into(), &"playback".into()));
    }
}

impl Context {
    /// Звук в колонки. До первого нажатия в игре браузер держит его на паузе: потом нужен `resume`.
    pub fn speakers() -> Result<Self, String> {
        play_through_silence();
        let speakers = AudioContext::new().map_err(|error| format!("{error:?}"))?;
        Ok(Self { speakers: Some(speakers.clone()), ..Self::over(speakers.unchecked_into()) })
    }

    /// Поверх готового контекста, например `OfflineAudioContext` в проверках.
    pub fn over(base: BaseAudioContext) -> Self {
        let outlet = Node(base.destination().into());
        Self { base, speakers: None, outlet, motor: Rc::default() }
    }

    pub(crate) const fn base(&self) -> &BaseAudioContext {
        &self.base
    }

    /// Секунды звука с начала.
    pub fn now(&self) -> f64 {
        self.base.current_time()
    }

    /// Отсчётов в секунду.
    pub fn rate(&self) -> f64 {
        f64::from(self.base.sample_rate())
    }

    pub fn is_running(&self) -> bool {
        self.base.state() == AudioContextState::Running
    }

    pub fn resume(&self) {
        if let Some(speakers) = &self.speakers {
            watch(speakers.resume());
        }
    }

    pub fn suspend(&self) {
        if let Some(speakers) = &self.speakers {
            watch(speakers.suspend());
        }
    }

    /// Вход колонок.
    pub const fn destination(&self) -> &Node {
        &self.outlet
    }

    pub fn buffer(&self, name: &str, channels: Vec<Vec<f32>>) -> Buffer {
        let samples = self.base.create_buffer(channels.len() as u32, channels[0].len() as u32, self.base.sample_rate()).unwrap_throw();
        for (index, channel) in channels.iter().enumerate() {
            samples.copy_to_channel(channel, index as i32).unwrap_throw();
        }
        Buffer::new(name, samples)
    }

    pub fn gain(&self, value: f64) -> Gain {
        let node = self.base.create_gain().unwrap_throw();
        let gain = Param(node.gain());
        gain.set(value);
        Gain { gain, node: Node(node.into()) }
    }

    pub fn filter(&self, kind: FilterKind, frequency: f64) -> Filter {
        let node = self.base.create_biquad_filter().unwrap_throw();
        node.set_type(match kind {
            FilterKind::Lowpass => BiquadFilterType::Lowpass,
            FilterKind::Highpass => BiquadFilterType::Highpass,
            FilterKind::Bandpass => BiquadFilterType::Bandpass,
            FilterKind::Highshelf => BiquadFilterType::Highshelf,
        });
        let filter = Filter { frequency: Param(node.frequency()), q: Param(node.q()), gain: Param(node.gain()), node: Node(node.into()) };
        filter.frequency.set(frequency);
        filter
    }

    pub fn panner(&self, pan: f64) -> Panner {
        let node = self.base.create_stereo_panner().unwrap_throw();
        let side = Param(node.pan());
        side.set(pan);
        Panner { pan: side, node: Node(node.into()) }
    }

    pub fn compressor(&self, press: Press) -> Compressor {
        let node = self.base.create_dynamics_compressor().unwrap_throw();
        for (param, value) in [
            (node.threshold(), press.threshold),
            (node.knee(), press.knee),
            (node.ratio(), press.ratio),
            (node.attack(), press.attack),
            (node.release(), press.release),
        ] {
            Param(param).set(value);
        }
        Compressor { node: Node(node.into()) }
    }

    /// Меняет каждый отсчёт по кривой: первая точка для -1, последняя для 1.
    pub fn shaper(&self, curve: Vec<f32>) -> Node {
        let node = self.base.create_wave_shaper().unwrap_throw();
        node.set_curve_opt_f32_array(Some(&Float32Array::from(curve.as_slice())));
        Node(node.into())
    }

    /// Отзвук места.
    pub fn convolver(&self, answer: &Buffer) -> Node {
        let node = self.base.create_convolver().unwrap_throw();
        node.set_buffer(Some(&answer.samples));
        Node(node.into())
    }

    /// Запоминает последние `length` отсчётов; длина это степень двойки от 32.
    pub fn analyser(&self, length: usize) -> Analyser {
        let tape = self.base.create_analyser().unwrap_throw();
        tape.set_fft_size(length as u32);
        Analyser { node: Node(tape.clone().into()), tape }
    }

    pub fn oscillator(&self, wave: Wave, frequency: f64) -> Oscillator {
        let node = self.base.create_oscillator().unwrap_throw();
        node.set_type(match wave {
            Wave::Sine => OscillatorType::Sine,
            Wave::Triangle => OscillatorType::Triangle,
            Wave::Sawtooth => OscillatorType::Sawtooth,
            Wave::Square => OscillatorType::Square,
        });
        let tone = Param(node.frequency());
        tone.set(frequency);
        Oscillator { frequency: tone, node: Node(node.into()) }
    }

    /// Запись на один раз.
    pub fn source(&self, buffer: &Buffer) -> Source {
        let node = self.base.create_buffer_source().unwrap_throw();
        node.set_buffer(Some(&buffer.samples));
        Source { rate: Param(node.playback_rate()), node: Node(node.into()) }
    }

    /// Запись по кругу, от и до в секундах.
    pub fn looped(&self, buffer: &Buffer, from: f64, to: f64) -> Source {
        let source = self.source(buffer);
        let node: &web_sys::AudioBufferSourceNode = source.node.0.unchecked_ref();
        node.set_loop(true);
        node.set_loop_start(from);
        node.set_loop_end(to);
        source
    }

    /// Загружает мотор в звуковой поток. Пока не готово, `motor` звать нельзя.
    pub fn prepare_motor(&self) -> Pending<()> {
        let load = || {
            let (ready, base) = (Pending::default(), self.base.clone());
            let answer = ready.clone();
            spawn_local(async move {
                let loaded = load_motor(base).await.inspect_err(|error| console::warn_2(&"Мотор:".into(), error));
                answer.settle(loaded.ok());
            });
            ready
        };
        self.motor.get_or_init(load).clone()
    }

    /// Мотор машины: выход 0 это выхлоп, выход 1 впуск. Случайность здесь своя, у звукового потока.
    pub fn motor(&self, recording: &Buffer, cycles: &MotorCycles, _: impl Random + Send + 'static) -> Motor {
        let options = AudioWorkletNodeOptions::new();
        options.set_number_of_inputs(0);
        options.set_number_of_outputs(2);
        options.set_output_channel_count(&Array::of2(&1.into(), &1.into()));
        let node = AudioWorkletNode::new_with_options(&self.base, "car-engine", &options).unwrap_throw();
        let message = Object::new();
        let marks =
            |runs: &Vec<Vec<f64>>| runs.iter().map(|run| run.iter().map(|&time| JsValue::from(time)).collect::<Array>()).collect::<Array>();
        let banks: Array =
            [&cycles.exhaust_load, &cycles.exhaust_coast, &cycles.intake_load, &cycles.intake_coast].into_iter().map(marks).collect();
        Reflect::set(&message, &"samples".into(), &Float32Array::from(&*recording.channel(0))).unwrap_throw();
        Reflect::set(&message, &"banks".into(), &banks).unwrap_throw();
        node.port().unwrap_throw().post_message(&message).unwrap_throw();
        let params = node.parameters().unwrap_throw();
        let param = |name| Param(params.get(name).unwrap_throw());
        Motor { rpm: param("rpm"), load: param("load"), node: Node(node.into()) }
    }
}

/// Узел графа. Пока ручка жива или узел звучит, он остаётся на месте.
#[derive(Clone)]
pub struct Node(AudioNode);

impl Node {
    pub fn connect(&self, target: &Self) {
        self.connect_output(0, target);
    }

    pub fn connect_output(&self, output: usize, target: &Self) {
        self.0.connect_with_audio_node_and_output(&target.0, output as u32).unwrap_throw();
    }

    fn stop_playing(&self, at: f64) {
        let player: &AudioScheduledSourceNode = self.0.unchecked_ref();
        let_go(player.stop_with_when(at.max(0.0)));
    }

    /// Звук качает параметр.
    pub fn modulate(&self, param: &Param) {
        self.0.connect_with_audio_param(&param.0).unwrap_throw();
    }

    /// Отключает от всего.
    pub fn disconnect(&self) {
        let_go(self.0.disconnect());
    }

    pub fn disconnect_from(&self, target: &Self) {
        let_go(self.0.disconnect_with_audio_node(&target.0));
    }
}

/// Параметр узла с расписанием. Нечисла он пропускает мимо: прежнее значение остаётся.
#[derive(Clone)]
pub struct Param(AudioParam);

impl Param {
    /// Ставит значение сразу.
    pub fn set(&self, value: f64) {
        if value.is_finite() {
            self.0.set_value(value as f32);
        }
    }

    pub fn set_at(&self, value: f64, at: f64) {
        let_go(self.0.set_value_at_time(value as f32, at));
    }

    /// С момента `at` приближается к цели; за `constant` секунд проходит две трети пути.
    pub fn glide(&self, target: f64, at: f64, constant: f64) {
        let_go(self.0.set_target_at_time(target as f32, at, constant));
    }

    pub fn linear_to(&self, value: f64, at: f64) {
        let_go(self.0.linear_ramp_to_value_at_time(value as f32, at));
    }

    pub fn exponential_to(&self, value: f64, at: f64) {
        let_go(self.0.exponential_ramp_to_value_at_time(value as f32, at));
    }

    /// Забывает всё, что назначено на это время и позже.
    pub fn cancel(&self, from: f64) {
        let_go(self.0.cancel_scheduled_values(from));
    }
}

impl Source {
    fn tape(&self) -> &web_sys::AudioBufferSourceNode {
        self.node.0.unchecked_ref()
    }

    /// Запись с этого места, обе величины в секундах. Время ноль или прошедшее значит «сразу».
    pub fn start(&self, at: f64, offset: f64) {
        let_go(self.tape().start_with_when_and_grain_offset(at.max(0.0), offset.max(0.0)));
    }

    pub fn start_for(&self, at: f64, offset: f64, duration: f64) {
        let_go(self.tape().start_with_when_and_grain_offset_and_grain_duration(at.max(0.0), offset.max(0.0), duration.max(0.0)));
    }

    pub fn stop(&self, at: f64) {
        self.node.stop_playing(at);
    }
}

impl Oscillator {
    pub fn start(&self, at: f64) {
        let tone: &AudioScheduledSourceNode = self.node.0.unchecked_ref();
        let_go(tone.start_with_when(at.max(0.0)));
    }

    pub fn stop(&self, at: f64) {
        self.node.stop_playing(at);
    }
}

impl Motor {
    pub fn stop(&self, at: f64) {
        let node: AudioWorkletNode = self.node.0.clone().unchecked_into();
        let wait = ((at - node.context().current_time()) * 1000.0).max(0.0) as i32;
        let stop = Closure::once_into_js(move || let_go(node.port().and_then(|port| port.post_message(&JsValue::NULL))));
        let window = web_sys::window().unwrap_throw();
        let_go(window.set_timeout_with_callback_and_timeout_and_arguments_0(stop.unchecked_ref(), wait));
    }
}

#[derive(Clone)]
pub struct Analyser {
    node: Node,
    tape: AnalyserNode,
}

impl Deref for Analyser {
    type Target = Node;

    fn deref(&self) -> &Node {
        &self.node
    }
}

impl Analyser {
    /// Последние отсчёты, обе стороны вместе.
    pub fn samples(&self) -> Vec<f32> {
        let mut samples = vec![0.0; self.tape.fft_size() as usize];
        self.tape.get_float_time_domain_data(&mut samples);
        samples
    }
}
