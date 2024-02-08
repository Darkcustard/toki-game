#version 330 core

uniform sampler2D tile_texture;
uniform sampler2D light_texture;
uniform vec2 window_resolution;

in vec2 bTexPos;
in float depth;
out vec4 FragColor;

void main()
{

    
    float xPix = gl_FragCoord.x / window_resolution.x;
    float yPix = gl_FragCoord.y / window_resolution.y;
    FragColor = texture(tile_texture, bTexPos) * texture(light_texture, vec2(xPix, yPix));

}