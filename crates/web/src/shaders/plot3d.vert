#version 300 es
 
in vec3 position;
in vec3 barycentric;
out vec3 vBarycentric;
out vec3 vPosition;

uniform mat4 modelViewMatrix;
uniform mat4 projectionMatrix;

void main() {
    vBarycentric = barycentric;
    vPosition = position;
    gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}
