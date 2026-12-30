#version 300 es
precision highp float;
in vec3 p, n, face;
out vec4 color;
uniform vec3 light, target;
uniform vec4 boxes[4]; // sin, cos, distance to near wall, width
uniform vec4 heights;
uniform vec4 windowRect; // center height, width, height, storey
uniform int count;
uniform float span;
uniform bool lit;
uniform bool ghost;

// Project the sunlight onto the ground and all receiving walls.
float shadow(out float contact){
 float shade=0.0;
 contact=0.0;
 for(int i=0;i<4;i++){
   if(i>=count)break;
   vec4 b=boxes[i];
   vec3 size=vec3(b.w,heights[i],9.0)*0.5;
   mat2 rot=mat2(b.y,-b.x,b.x,b.y);
   vec3 q=p+n*0.035;
   q.xz=rot*q.xz;
   q.yz-=vec2(size.y,b.z+4.5);
   vec3 d=light;
   d.xz=rot*d.xz;
   vec3 inv=1.0/mix(d,vec3(0.00001),lessThan(abs(d),vec3(0.00001)));
   vec3 a=(-size-q)*inv, c=(size-q)*inv;
   vec3 lo=min(a,c),hi=max(a,c);
   float enter=max(max(lo.x,lo.y),max(lo.z,0.0));
   float leave=min(min(hi.x,hi.y),hi.z);
   shade=max(shade,smoothstep(0.0,0.28,leave-enter));
   contact=max(contact,exp(-length(max(abs(q.xz)-size.xz,0.0))*0.55));
 }
 return shade;
}
float grid(vec2 point){
 vec2 q=abs(fract(point-0.5)-0.5)/max(fwidth(point),vec2(0.001));
 return 1.0-min(min(q.x,q.y),1.0);
}
void main(){
 if(ghost){color=vec4(vec3(0.34+0.09*n.y),0.19);return;}
 float ao;
 float dark=shadow(ao);
 float day=smoothstep(-0.06,0.14,light.y);
 float direct=max(0.0,dot(light,n))*(1.0-dark)*day;
 vec3 col;
 if(face.z<0.5){
   float fade=smoothstep(0.6,2.3,length(p.xz-target.xz)/span);
   col=mix(vec3(0.83,0.89,0.91),vec3(0.92,0.95,0.95),day);
   col-=vec3(0.073,0.055,0.04)*grid(p.xz/5.0);
   col-=vec3(0.25,0.20,0.15)*dark*day;
   col-=0.17*ao;
   col=mix(col,vec3(0.82,0.90,0.96),fade);
 } else {
   bool own=face.z<1.5;
   vec3 paint=own?vec3(0.98,0.97,0.92):vec3(0.88,0.91,0.94);
   if(n.y>0.5){
     float edge=min(min(face.x,own?20.0-face.x:face.x),min(face.y,9.0-face.y));
     col=mix(paint*0.87,paint,step(edge,0.38));
   }else{
     float level=own?windowRect.w:3.0;
     vec2 tile=fract(face.xy/vec2(3.35,level));
     float glass=step(0.16,tile.x)*step(tile.x,0.84)*step(0.23,tile.y)*step(tile.y,0.83);
     if(abs(n.x)>0.99&&own) glass*=step(2.0,face.x)*step(face.x,7.0);
     if(tile.y<0.07)paint*=0.88;
     vec3 pane=mix(vec3(0.30,0.43,0.54),vec3(0.64,0.77,0.84),tile.y);
     pane+=0.16*step(abs(tile.x-0.5),0.019);
     pane*=1.0-0.14*step(0.74,tile.y);
     col=mix(paint,pane,glass);
     col*=0.88+0.12*smoothstep(0.0,3.0,p.y);
   }
   col*=vec3(0.66,0.74,0.83)+vec3(0.34,0.28,0.20)*direct+0.09*n.y+0.045*n.z;
   if(own && n.z>0.99){
     vec2 dist=abs(vec2(p.x,p.y-windowRect.x))-windowRect.yz*0.5;
     float edge=max(dist.x,dist.y);
     if(edge<0.28)col=vec3(0.09,0.22,0.35);
     if(edge<0.0)col=lit?vec3(1.0,0.85,0.05):vec3(0.18,0.50,0.84);
   }
 }
 color=vec4(col*mix(vec3(0.55,0.64,0.76),vec3(1.0),day),1.0);
}
