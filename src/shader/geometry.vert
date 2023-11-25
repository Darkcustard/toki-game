#version 330 core

//uniforms
layout (points) in;
layout (triangle_strip, max_vertices = 3) out;


vec4 center;

void main() { 

      
center = vec4(gl_Position.x, gl_Position.y, gl_Position.z, 0);

center + vec4(0.0, 0.5, 0.0, 0.0);
EmitVertex();


center + vec4(0.0, 0.5, 0.0, 0.0);
EmitVertex();


center + vec4(0.0, 0.5, 0.0, 0.0);
EmitVertex();

EndPrimitive();
    


} 