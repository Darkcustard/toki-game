#version 330 core

uniform sampler2D light_texture;
uniform sampler2D environment_texture;
uniform vec2 window_resolution;

out vec4 FragColor;

void main(){

    vec2 sample_coords = gl_FragCoord.xy/window_resolution;

    FragColor = texture(environment_texture, sample_coords) * texture(light_texture, sample_coords);
    
}