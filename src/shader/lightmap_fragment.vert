#version 330 core

uniform vec3 light_colors[100];
uniform vec2 light_positions[100];
uniform float light_radii[100];
uniform float light_brightnesses[100];
uniform int light_count;

out vec4 FragColor; 

vec2 coordinates;

void main()
{

    vec4 final_color = vec4(0.0, 0.0, 0.0, 0.0);

    for (int i = 0; i < light_count; i++ ){

        vec3 light_color = normalize(light_colors[i]);
        vec2 light_position = light_positions[i];
        float light_radius = light_radii[i];
        float light_brightness = light_brightnesses[i];


        // Calculate Light's contribution to final color
        float x = gl_FragCoord.x / 1000.0;
        float y = gl_FragCoord.y / 1000.0;
        coordinates = vec2(x, y);
        float light_dist = distance(light_position, coordinates);


        float brightness = ( light_radius - light_dist ) / light_radius * light_brightness;
        vec3 color = brightness * light_color;
        color = max(color, vec3(0.0));

        final_color += vec4(color, 1.0);

    }


    FragColor = final_color;
} 