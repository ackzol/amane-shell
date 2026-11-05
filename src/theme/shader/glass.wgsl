
fn rounded_box(
    p: vec2<f32>,
    half_size: vec2<f32>,
    radius: f32
) -> f32 {
    let q = abs(p) - half_size + vec2<f32>(radius);

    return length(max(q, vec2<f32>(0.0)))
        + min(max(q.x, q.y), 0.0)
        - radius;
}

@fragment
fn main(input: Corner) -> @location(0) vec4<f32> {
    // --------------------------------------------------
    // 1. Coordinates
    // --------------------------------------------------

    let uv = input.uv;
    let aspect = size.x / max(size.y, 1.0);

    let p = (uv - vec2<f32>(0.5))
        * vec2<f32>(aspect, 1.0);

    // --------------------------------------------------
    // 2. Read Amane shader values
    // --------------------------------------------------

    // [0] Dark tint RGB + opacity
    let base = values[0].rgb;
    let opacity = values[0].a;

    // [1] Fresnel RGB + strength
    let fresnel_color = values[1].rgb;
    let fresnel_strength = values[1].a;

    // [2] Reflection RGB + strength
    let reflection_color = values[2].rgb;
    let reflection_strength = values[2].a;

    // [3] Highlight RGB + strength
    let highlight_color = values[3].rgb;
    let highlight_strength = values[3].a;

    // [4] Edge RGB + strength
    let edge_color = values[4].rgb;
    let edge_strength = values[4].a;

    // [5] Corner radius + edge width
    let radius = values[5].x;
    let edge_width = values[5].y;

    // [6] Reflection frequency + angle + speed + sharpness
    let reflection_frequency = values[6].x;
    let reflection_angle = values[6].y;
    let reflection_speed = values[6].z;
    let reflection_sharpness = values[6].w;

    // --------------------------------------------------
    // 3. Rounded rectangle mask
    // --------------------------------------------------

    let box_distance = rounded_box(
        p,
        vec2<f32>(aspect * 0.5, 0.5),
        radius
    );

    let aa = max(fwidth(box_distance), 0.001);

    let mask = 1.0 - smoothstep(
        0.0,
        aa,
        box_distance
    );

    // --------------------------------------------------
    // 4. Surface normal approximation
    // --------------------------------------------------

    let gradient = vec2<f32>(
        dpdx(box_distance),
        dpdy(box_distance)
    );

    let normal = normalize(
        vec3<f32>(-gradient, 0.35)
    );

    let view_direction = vec3<f32>(
        0.0,
        0.0,
        1.0
    );

    // --------------------------------------------------
    // 5. Fresnel reflection
    // --------------------------------------------------

    let facing = clamp(
        dot(normal, view_direction),
        0.0,
        1.0
    );

    let fresnel = pow(
        1.0 - facing,
        4.0
    );

    // --------------------------------------------------
    // 6. Animated glass reflection
    // --------------------------------------------------

    let sweep = uv.x * reflection_frequency
        + uv.y * reflection_angle
        - time * reflection_speed;

    let reflection = pow(
        max(
            0.0,
            1.0 - abs(fract(sweep) - 0.5) * reflection_sharpness
        ),
        5.0
    );

    // --------------------------------------------------
    // 7. Specular highlight
    // --------------------------------------------------

    let highlight_position = vec2<f32>(
        0.28,
        0.12
    );

    let highlight_distance = distance(
        uv,
        highlight_position
    );

    let highlight = exp(
        -highlight_distance * 18.0
    );

    // --------------------------------------------------
    // 8. Inner edge lighting
    // --------------------------------------------------

    let edge = 1.0 - smoothstep(
        0.0,
        max(edge_width, 0.001),
        abs(box_distance + edge_width * 0.65)
    );

    // --------------------------------------------------
    // 9. Compose glass colour
    // --------------------------------------------------

    var color = base;

    // Fresnel reflection
    color += fresnel_color
        * fresnel
        * fresnel_strength;

    // Animated reflection
    color += reflection_color
        * reflection
        * reflection_strength;

    // Specular highlight
    color += highlight_color
        * highlight
        * highlight_strength;

    // Edge lighting
    color += edge_color
        * edge
        * edge_strength;

    // --------------------------------------------------
    // 10. Transparency
    // --------------------------------------------------

    let alpha = mask * opacity;

    // Premultiplied-alpha output
    return vec4<f32>(
        color * alpha,
        alpha
    );
}
