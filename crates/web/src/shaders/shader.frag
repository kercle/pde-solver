#version 300 es
    
precision highp float;

const int SOLID_COLOR = 0;
const int COLOR_GRADIENT = 1;

uniform int mode;
uniform vec3 color;

out vec4 outColor;

vec4 solidColor() {
    return vec4(color, 1);
}

void main() {
    if (mode == SOLID_COLOR) {
        outColor = solidColor();
    } else {
        outColor = vec4(0.0, 0.0, 0.0, 1.0);
    }
}
