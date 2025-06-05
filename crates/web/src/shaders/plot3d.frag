#version 300 es

precision highp float;

const float lineWidth = 0.8;

uniform float zLow;
uniform float zHigh;
uniform vec3 color;

in vec3 vBarycentric;
in vec3 vPosition;
out vec4 outColor;

float edgeFactor() {
    vec3 d = fwidth(vBarycentric);
    vec3 a3 = smoothstep(vec3(0.0), d * lineWidth, vBarycentric);
    return min(min(a3.x, a3.y), a3.z);
}

vec3 zColor(float z) {
    float zNormalized = (z - zLow) / (zHigh - zLow);

    vec3 stop000 = vec3(0.267, 0.004, 0.329);
    vec3 stop025 = vec3(0.282, 0.140, 0.457);
    vec3 stop050 = vec3(0.254, 0.265, 0.530);
    vec3 stop075 = vec3(0.207, 0.553, 0.372);
    vec3 stop100 = vec3(0.993, 0.906, 0.144);

    if (zNormalized <= 0.0) {
        return stop000;
    }
    if (zNormalized <= 0.25) {
        return mix(stop000, stop025, zNormalized * 4.0);
    }
    if (zNormalized <= 0.50) {
        return mix(stop025, stop050, (zNormalized - 0.25) * 4.0);
    }
    if (zNormalized <= 0.75) {
        return mix(stop050, stop075, (zNormalized - 0.50) * 4.0);
    }
    if (zNormalized <= 1.0) {
        return mix(stop075, stop100, (zNormalized - 0.75) * 4.0);
    }
    return stop100;
}

void main() {
    const float brightness = 1.0;

    vec3 heightColor = zColor(vPosition.y);
    vec3 resultColor = vec3(edgeFactor()) * heightColor;
    float max_value = max(max(resultColor.r, resultColor.g), resultColor.b);
    outColor = vec4(resultColor, 1.0) / brightness + (1.0 - 1.0 / brightness);
}
