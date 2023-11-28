#version 330 core

uniform sampler2D tex;

in vec2 bTexPos;
in vec4 bColor;
out vec4 FragColor;

void main()
{
    //FragColor = texture(tex, bTexPos);
    FragColor = bColor;

} 