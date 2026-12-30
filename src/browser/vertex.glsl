#version 300 es
layout(location=0) in vec3 pos;
layout(location=1) in vec3 normal;
layout(location=2) in vec3 surface;
uniform vec3 target, rightAxis, upAxis, eye;
uniform vec4 lens;
out vec3 p, n, face;
void main(){
 vec3 v=pos-target;
 float depth=dot(v,eye);
 float w=1.0-depth*lens.z;
 gl_Position=vec4(dot(v,rightAxis)*lens.x,dot(v,upAxis)*lens.y,-depth*lens.w,w);
 p=pos;
 n=normal;
 face=surface;
}
