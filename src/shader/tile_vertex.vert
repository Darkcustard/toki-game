#version 330 core

layout (location = 0) in vec3 aPos;
layout (location = 1) in vec2 aTexPos;

out vec2 bTexPos;


void main()
{
    bTexPos = aTexPos;
    gl_Position = vec4(aPos.x, aPos.y, 0.0, 1.0);


}