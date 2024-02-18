#version 330 core

layout (location = 0) in vec2 aPos;
layout (location = 1) in vec3 aColor;

uniform vec2 perspective;
uniform vec2 window_resolution;

out vec3 bColor;

void main(){

    bColor = aColor;
    float aspect_ratio = window_resolution.x / window_resolution.y;

    gl_Position = vec4((aPos.x - perspective.x)/aspect_ratio, aPos.y - perspective.y, 1.0, 1.0);

    
}