// Each instance is a luminous capsule, including the degenerate case of a point.
// Units are physical pixels relative to the viewport's top-left corner.
cbuffer View : register(b0) {
    float2 clipScale;
    float intensity;
    float unused;
};

struct Vertex {
    float4 position : SV_POSITION;
    float2 local : TEXCOORD0;
    nointerpolation float3 shape : TEXCOORD1;
    nointerpolation float3 rgb : COLOR;
};

Vertex vs(float4 ends : POSITION, float2 shape : TEXCOORD, float4 color : COLOR, uint corner : SV_VertexID) {
    float2 delta = ends.zw - ends.xy;
    float len = length(delta);
    float2 tangent = len > .0001 ? delta / len : float2(1, 0);
    float2 normal = float2(-tangent.y, tangent.x);
    float margin = max(abs(shape.x) + .7, shape.y);
    float2 local = float2((corner & 1) ? len + margin : -margin, (corner & 2) ? margin : -margin);
    float2 pixel = ends.xy + tangent * local.x + normal * local.y;
    Vertex v;
    v.position = float4(pixel * clipScale + float2(-1, 1), 0, 1);
    v.shape = float3(len, shape.x, rcp(max(.01, shape.y)));
    v.local = local;
    v.rgb = color.rgb * intensity;
    return v;
}

float4 ps(Vertex v) : SV_TARGET {
    float2 d = v.local;
    d.x -= clamp(d.x, 0, v.shape.x);
    float dist = length(d);
    float radius = v.shape.y;
    // Integrate a narrow line across one pixel. Negative radius means a soft mote.
    float body = saturate(.5 + radius - dist) - saturate(.5 - radius - dist);
    float falloff = saturate(1 - dist * v.shape.z);
    float halo = falloff * falloff;
    float light = radius < 0 ? halo : max(body, .26 * halo * halo);
    return float4(v.rgb * light, 1);
}
