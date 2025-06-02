#version 300 es

precision highp float;

const float lineWidth = 1.0;
uniform vec3 color;

in vec3 vBarycentric;
in vec3 vPosition;
out vec4 outColor;

float edgeFactor() {
    vec3 d = fwidth(vBarycentric);
    vec3 a3 = smoothstep(vec3(0.0), d * lineWidth, vBarycentric);
    return min(min(a3.x, a3.y), a3.z);
}

void main() {
    vec3 heightColor = color.xyz * sin(10.0 * vPosition.y) * 0.25 + 0.75;
    outColor = vec4(min(vec3(edgeFactor()), heightColor), 1.0);
}
