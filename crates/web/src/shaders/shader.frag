#version 300 es

precision highp float;

const int SOLID_COLOR = 0;
const int COLOR_GRADIENT = 1;

const float lineWidth = 1.0;

uniform int mode;
uniform vec3 color;

in vec3 vbc;
in vec3 vPosition;
out vec4 outColor;

vec4 solidColor() {
    return vec4(color, 1);
}

float edgeFactor() {
    vec3 d = fwidth(vbc);
    vec3 a3 = smoothstep(vec3(0.0), d * lineWidth, vbc);
    return min(min(a3.x, a3.y), a3.z);
}

void main() {
    if (mode == SOLID_COLOR) {
        vec3 heightColor = color.xyz * sin(10.0 * vPosition.y) * 0.25 + 0.75;
        outColor = vec4(min(vec3(edgeFactor()), heightColor), 1.0);
    } else {
        outColor = solidColor();
    }
}
