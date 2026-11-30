struct Params {
    base_color: vec4f,
    factors: vec4f, // metallic, roughness, normal scale, occlusion strength
    emissive: vec4f, // rgb emissive, w enables flat shading for this draw
    uv_rows: array<vec4f, 10>,
};

const PI: f32 = 3.141592653589793;

fn pbr_uv(uv: vec2f, slot: u32) -> vec2f {
    let point = vec3f(uv, 1.0);
    return vec2f(dot(params.uv_rows[2u * slot].xyz, point),
        dot(params.uv_rows[2u * slot + 1u].xyz, point));
}

fn fresnel_weight(cosine: f32) -> f32 {
    let x = 1.0 - saturate(cosine);
    let x2 = x * x;
    return x2 * x2 * x;
}

fn direct_brdf(n: vec3f, v: vec3f, l: vec3f, nv: f32, a2: f32, f0: vec3f, diffuse: vec3f) -> vec3f {
    let nl = saturate(dot(n, l));
    if nl <= 0.0 {
        return vec3f(0.0);
    }
    let h = safe_normalize(v + l);
    let nh = saturate(dot(n, h));
    let f = mix(f0, vec3f(1.0), fresnel_weight(dot(v, h)));

    // GGX distribution and height-correlated Smith visibility (includes
    // the Cook–Torrance denominator of 4 * NdotL * NdotV).
    let nh2 = nh * nh;
    let d = (1.0 - nh2) + nh2 * a2;
    let distribution = a2 / (PI * d * d);
    let gv = nl * sqrt(nv * nv * (1.0 - a2) + a2);
    let gl = nv * sqrt(nl * nl * (1.0 - a2) + a2);
    let visibility = 0.5 / (gv + gl);
    return nl * ((1.0 - f) * diffuse / PI + f * distribution * visibility);
}

fn material_fragment(fragment: Fragment) -> vec4f {
    let base = params.base_color * textureSample(texture_0, sampler_0, pbr_uv(fragment.uv, 0u));
    let mr = textureSample(texture_1, sampler_1, pbr_uv(fragment.uv, 1u)).gb;
    let packed = textureSample(texture_2, sampler_2, pbr_uv(fragment.uv, 2u)).rgb * 2.0 - 1.0;
    let ao = textureSample(texture_3, sampler_3, pbr_uv(fragment.uv, 3u)).r;
    let emission = params.emissive.rgb * textureSample(texture_4, sampler_4, pbr_uv(fragment.uv, 4u)).rgb;
    let metallic = saturate(params.factors.x * mr.y);
    let roughness = clamp(params.factors.y * mr.x, 0.09, 1.0);
    let a = roughness * roughness;
    let f0 = mix(vec3f(0.04), base.rgb, metallic);
    let diffuse = (1.0 - metallic) * base.rgb;
    var n = fragment.normal;
    if params.emissive.w != 0.0 {
        let dx = dpdx(fragment.position);
        let dy = dpdy(fragment.position);
        // Framebuffer Y grows down; dy × dx points towards the viewer.
        n = safe_normalize(cross(dy, dx));
        n = select(-n, n, fragment.front_facing);
        if params.factors.z != 0.0 {
            let uv_x = dpdx(fragment.uv);
            let uv_y = dpdy(fragment.uv);
            let determinant = uv_x.x * uv_y.y - uv_x.y * uv_y.x;
            if determinant != 0.0 {
                let t = safe_normalize((dx * uv_y.y - dy * uv_x.y) * sign(determinant));
                let v = (dy * uv_x.x - dx * uv_y.x) * sign(determinant);
                let bitangent = cross(n, t);
                let b = bitangent * sign(dot(bitangent, v));
                let xy = packed.xy * params.factors.z;
                n = safe_normalize(t * xy.x + b * xy.y + n * packed.z);
            }
        }
    } else if params.factors.z != 0.0 {
        let t = safe_normalize(fragment.tangent.xyz - n * dot(n, fragment.tangent.xyz));
        let b = cross(n, t) * select(-1.0, 1.0, fragment.tangent.w > 0.0);
        let xy = packed.xy * params.factors.z;
        n = safe_normalize(t * xy.x + b * xy.y + n * packed.z);
    }
    n = select(-n, n, fragment.front_facing);
    let v = fragment.view;
    let nv = saturate(dot(n, v));
    let reflection = reflect(-v, n);

    // Approximate a rough environment reflection from the existing ambient
    // light, with a brighter upper hemisphere even for a constant ambient.
    let sky = 1.0 + (1.0 - a) * (0.25 + 0.75 * reflection.y);
    let env = sky * mix(ambient_light(reflection), ambient_light(n), a);
    let env_fresnel = mix(f0, max(f0, vec3f(1.0 - roughness)), fresnel_weight(nv));
    let ambient = (1.0 - env_fresnel) * diffuse * max(vec3f(0.0), ambient_light(n))
        + env_fresnel * max(vec3f(0.0), env);
    var color = emission + mix(1.0, ao, saturate(params.factors.w)) * ambient;
    for (var i = 0u; i < min(frame.light_count, MAX_LIGHTS); i++) {
        let light = frame.lights[i];
        color += light.color.rgb * direct_brdf(n, v, light.to_light.xyz, nv, a * a, f0, diffuse);
    }
    return vec4f(color, base.a);
}
