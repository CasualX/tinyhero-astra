#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
precision highp sampler2D;
#endif
VARYING vec2 uv;
VARYING vec3 ray;
uniform vec3 u_eye;
#ifdef VERTEX_SHADER
in vec2 a_pos;
in vec2 a_uv;
uniform mat4 u_transform;
void main(){
	uv=a_uv;
	vec4 p=inverse(u_transform)*vec4(a_pos,0.,1.);
	ray=p.xyz/p.w-u_eye;
	gl_Position=vec4(a_pos,0.,1.);
}
#endif
#ifdef FRAGMENT_SHADER
#include "grain.glsl"
uniform sampler2D u_reflection;
uniform sampler2D u_shadow;
uniform float u_time;
uniform vec2 u_size;
uniform int u_shop;
uniform vec3 u_toy;
out vec4 frag;

vec3 tiles(){
	vec3 p=u_eye-ray*(u_eye.z/min(-.0001,ray.z));
	if(ray.z>=0. || p.y< -6.)return vec3(.12,.06,.24);
	vec2 q=p.xy/1.26;
	vec2 d=abs(fract(q)-.5);
	float edge=max(d.x,d.y);
	float parity=mod(floor(q.x)+floor(q.y),2.);
	vec3 tile=mix(vec3(.115,.073,.198),vec3(.974,.91,.86),parity);
	float aa=max(.0001,fwidth(edge));
	tile*=1.-.77*smoothstep(.486-aa,.495+aa,edge);
	tile+=.21*smoothstep(.447,.485,edge);
	vec3 reflection=texture(u_reflection,uv).rgb;
	vec3 c=mix(tile,reflection,.33+pow(1.-normalize(-ray).z,3.)*.45);
	float shade=texture(u_shadow,p.xy/32.+.5).r;
	c*=.77+.23*step(.498,shade);
	c*=1.-.45*smoothstep(3.,4.57,abs(p.x));
	vec2 delta=(p.xy-u_toy.xy)*vec2(1.2,1.7);
	c*=1.-.49*exp(-dot(delta,delta)*2.1);
	return c;
}

float stars(vec2 p,float scale){
	vec2 cell=p*scale;
	vec2 id=floor(cell);
	float seed=hash(id);
	vec2 f=fract(cell)-.15-.7*vec2(hash(id+7.),hash(id-3.));
	float r=dot(f,f);
	float a=exp(-r*990.)+.16*exp(-r*64.);
	if(seed>.96)a+=.72*exp(-min(f.x*f.x,f.y*f.y)*2100.-r*39.);
	return a*smoothstep(.66,.95,seed)*(.74+.26*sin(seed*100.+u_time*2.7));
}
void main(){
	vec2 p=(uv-.5)*u_size/min(u_size.x,u_size.y);
	vec3 color;
	if(u_shop==1){
		color=tiles();
	}else{
		vec2 sky=p+vec2(u_time*.004,0.);
		float nebula=noise(sky*2.+6.)*.78+noise(sky*6.)*.22;
		color=mix(vec3(.036,.024,.141),vec3(.235,.12,.475),nebula);
		color+=vec3(.014,.123,.23)*exp(-4.*dot(p,p));
		color+=vec3(1.,.8,.47)*stars(sky,7.)+vec3(.52,.7,1.)*stars(p,26.);
	}
	color*=1.-.36*smoothstep(.26,1.1,length(p));
	frag=vec4(color,1.);
}
#endif
