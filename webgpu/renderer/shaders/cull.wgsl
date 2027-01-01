// Отсечение на видеокарте. Каждая кучка это до 128 треугольников или до 8 предметов с общей коробкой.
// Что не видно или закрыто ближними стенами, в буфер для рисования не попадает.
struct View {
    matrix: mat4x4<f32>,
    // 1: проверять по глубине ближних стен
    is_covered: u32,
    first_task: u32,
}

struct Cluster {
    center: vec3<f32>,
    source_at: u32,
    reach: vec3<f32>,
    words: u32,
    elements: u32,
}

struct Task {
    cluster: u32,
    call: u32,
}

// Вызов рисования: куда складывать и какой счётчик растить.
struct Call {
    place: u32,
    counter: u32,
    stride: u32,
    rest: u32,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> clusters: array<Cluster>;
@group(0) @binding(2) var<storage, read> tasks: array<Task>;
@group(0) @binding(3) var<storage, read> calls: array<Call>;
@group(0) @binding(4) var<storage, read> source: array<u32>;
@group(0) @binding(5) var<storage, read_write> packed: array<u32>;
@group(0) @binding(6) var<storage, read_write> counters: array<atomic<u32>>;
@group(0) @binding(7) var depths: texture_2d<f32>;

const NOWHERE = 0xffffffffu;
var<workgroup> place: u32;

fn is_visible(cluster: Cluster) -> bool {
    var low = vec3<f32>(1e9);
    var high = vec3<f32>(-1e9);
    var outside = array<u32, 6>(0u, 0u, 0u, 0u, 0u, 0u);
    var is_near = false;
    for (var i = 0u; i < 8u; i++) {
        let corner = vec3<f32>(vec3<u32>(i, i >> 1u, i >> 2u) & vec3<u32>(1u)) * 2. - 1.;
        let clip = view.matrix * vec4<f32>(cluster.center + cluster.reach * corner, 1.);
        outside[0] += u32(clip.x < -clip.w);
        outside[1] += u32(clip.x > clip.w);
        outside[2] += u32(clip.y < -clip.w);
        outside[3] += u32(clip.y > clip.w);
        outside[4] += u32(clip.z < -clip.w);
        outside[5] += u32(clip.z > clip.w);
        is_near = is_near || clip.w < .2;
        let spot = clip.xyz / clip.w;
        low = min(low, spot);
        high = max(high, spot);
    }
    for (var i = 0u; i < 6u; i++) {
        if (outside[i] == 8u) {
            return false;
        }
    }
    if (is_near || view.is_covered == 0u) {
        return true;
    }
    let size = vec2<f32>(textureDimensions(depths));
    let near_edge = clamp(vec2<f32>(low.x, -high.y) * .5 + .5, vec2<f32>(0.), vec2<f32>(1.)) * size;
    let far_edge = clamp(vec2<f32>(high.x, -low.y) * .5 + .5, vec2<f32>(0.), vec2<f32>(1.)) * size;
    let span = max(far_edge.x - near_edge.x, far_edge.y - near_edge.y);
    let level = min(i32(ceil(log2(max(span, 1.)))), i32(textureNumLevels(depths)) - 1);
    let last = vec2<i32>(textureDimensions(depths, level)) - 1;
    let a = min(vec2<i32>(near_edge) >> vec2<u32>(u32(level)), last);
    let b = min(vec2<i32>(far_edge) >> vec2<u32>(u32(level)), last);
    let farthest = max(
        max(textureLoad(depths, a, level).r, textureLoad(depths, b, level).r),
        max(textureLoad(depths, vec2<i32>(a.x, b.y), level).r, textureLoad(depths, vec2<i32>(b.x, a.y), level).r),
    );
    return low.z * .5 + .5 <= farthest;
}

@compute @workgroup_size(64)
fn cull(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) local: u32) {
    let task = tasks[view.first_task + group.x];
    let cluster = clusters[task.cluster];
    let call = calls[task.call];
    if (local == 0u) {
        place = NOWHERE;
        if (is_visible(cluster)) {
            place = call.place + atomicAdd(&counters[call.counter], cluster.elements) * call.stride;
        }
    }
    let start = workgroupUniformLoad(&place);
    if (start == NOWHERE) {
        return;
    }
    for (var word = local; word < cluster.words; word += 64u) {
        packed[start + word] = source[cluster.source_at + word];
    }
}
