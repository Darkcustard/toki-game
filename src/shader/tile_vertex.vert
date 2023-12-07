#version 330 core

layout (location = 0) in vec3 aPos;
layout (location = 1) in vec2 aTexPos;
layout (location = 2) in vec4 aColor;

out vec2 bTexPos;
out vec4 bColor;


void main()
{
    bColor = aColor;
    bTexPos = aTexPos;

    gl_Position = vec4(aPos.x, aPos.y, aPos.z, 1.0);


}