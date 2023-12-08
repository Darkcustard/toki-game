#version 330 core

uniform vec2 light_positions[1000];
uniform float light_radii[1000];
uniform vec3 light_colors[1000];
uniform float light_brightnesses[1000];
uniform int light_count;

out vec4 FragColor; 

vec4 final_color;


void main()
{

    final_color = vec4(0.0, 0.0, 0.0, 0.0);

    for (int i = 0; i < light_count; i++ ){

        vec3 light_color = light_colors[i];
        vec2 light_position = light_positions[i];
        float light_radius = light_radii[i];
        float light_brightness = light_brightnesses[i];


        // Calculate Light's contribution to final color
        float light_dist = distance(light_position, gl_FragCoord.xy);
        float brightness = ( light_radius - light_dist ) / light_radius * light_brightness;
        vec3 color = brightness * light_color;

        if (dot(color, vec3(1.0, 1.0, 1.0)) < 0.0) {
            color = vec3(0.0, 0.0, 0.0);
        }

        final_color += vec4(color, 0.0);

    }


    FragColor = final_color;
} 