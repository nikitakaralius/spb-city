// раскладка фасада: сетка окон и размеры проёма
var<private> H: f32;
var<private> L: f32;
var<private> st: f32;
var<private> sd: f32;
var<private> fh: f32;
var<private> nf: f32;
var<private> bw: f32;
var<private> nb: f32;
var<private> bs: f32;
var<private> co: f32;
var<private> ehs: f32;
var<private> street: bool;
var<private> shop: bool;
var<private> nowin: bool;
var<private> yard: bool;
var<private> old: bool;
var<private> ii: f32;
var<private> jj: f32;
var<private> wh: f32;
var<private> sy: f32;
var<private> hh: f32;

// 0 окно, 1 витрина, 2 дверь, 3 лоджия, -1 глухо
var<private> kind: i32;
var<private> arched: bool;
var<private> arc = false;
var<private> rz = false;
var<private> quo = false;
var<private> fw_: f32;
var<private> wk: f32;
var<private> hk: f32;
var<private> bs_: f32;

// ризалит, руст на углах; наличник, ширина и высота окна, пояс этажа; глухо за башенкой
var<private> bT: vec2f;
