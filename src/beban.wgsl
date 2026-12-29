struct Atur { benih: u32, mode: u32, putaran: u32, panjang: u32 }

@group(0) @binding(0) var<storage, read_write> data: array<u32>;
@group(0) @binding(1) var<storage, read_write> galat: array<atomic<u32>, 4>;
@group(0) @binding(2) var<uniform> atur: Atur;
@group(0) @binding(3) var<storage, read> kolam: array<u32>;

fn acak(n: u32) -> u32 {
    var x = n * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    return (x >> 22u) ^ x;
}

fn pola(i: u32) -> u32 {
    return acak(i ^ atur.benih);
}

@compute @workgroup_size(256)
fn memori(@builtin(global_invocation_id) id: vec3<u32>, @builtin(num_workgroups) kelompok: vec3<u32>) {
    let i = id.y * kelompok.x * 256u + id.x;
    if (i >= atur.panjang) { return; }
    if (atur.mode == 0u) {
        data[i] = pola(i);
    } else if (data[i] != pola(i)) {
        atomicAdd(&galat[0], 1u);
    }
}

@compute @workgroup_size(256)
fn tenaga(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    var n = acak(i ^ atur.benih);
    let dasar = vec4<f32>(0.11, 0.23, 0.37, 0.41) + f32(i % 997u) * 0.0005;
    var a = dasar;
    var b = dasar + 0.013;
    var c = dasar + 0.027;
    var d = dasar + 0.039;
    let ujung = arrayLength(&kolam) - 1u;
    for (var p = 0u; p < atur.putaran; p++) {
        for (var q = 0u; q < 16u; q++) {
            a = fma(-3.9 * a, a, 3.9 * a);
            b = fma(-3.8 * b, b, 3.8 * b);
            c = fma(-3.7 * c, c, 3.7 * c);
            d = fma(-3.6 * d, d, 3.6 * d);
        }
        n = acak(n ^ kolam[n & ujung]);
    }
    let s = bitcast<vec4<u32>>(a) ^ bitcast<vec4<u32>>(b) ^ bitcast<vec4<u32>>(c) ^ bitcast<vec4<u32>>(d);
    let hasil = s.x ^ (s.y << 1u) ^ (s.z << 2u) ^ (s.w << 3u) ^ n;
    if (atur.mode == 0u) {
        data[i] = hasil;
    } else if (data[i] != hasil) {
        atomicAdd(&galat[0], 1u);
    }
}
