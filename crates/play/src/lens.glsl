#version unified 330 core, 300 es
#ifdef GLSL_ES
precision highp float;
precision highp sampler2D;
#endif
VARYING vec2 uv;
#ifdef VERTEX_SHADER
in vec2 a_pos;
in vec2 a_uv;
void main(){
	uv=a_uv;
	gl_Position=vec4(a_pos,0.,1.);
}
#endif
#ifdef FRAGMENT_SHADER
uniform sampler2D u_source;
uniform sampler2D u_depth;
uniform vec2 u_clip;
uniform float u_distance;
uniform sampler2D u_soft;
uniform sampler2D u_glow;
uniform sampler2D u_halo;
uniform float u_glow_strength;
uniform float u_saturation;
uniform int u_pass;
uniform float u_damage;
uniform vec4 u_camera;
uniform int u_world;
uniform float u_time;
out vec4 frag;

// Only the jungle has light shafts. Their phase follows map coordinates.
vec3 haze(vec2 p) {
	float wash=smoothstep(-1.,1.,p.y-.45*p.x);
	if(u_world==1) return vec3(.115,.062,.088)*wash+vec3(.035,.013,.024);
	if(u_world==3) return mix(vec3(.019,.003,.026),vec3(.094,.042,.062),wash);
	if(u_world==4) return mix(vec3(.012,.002,.033),vec3(.048,.019,.082),wash);
	vec2 world = u_camera.xy + vec2(p.x,-p.y)*u_camera.zw;
	float s=dot(world, vec2(.92,-.64)) + u_time*.11;
	float beam=.5+.24*sin(s)+.16*sin(2.37*s+.5)+.1*sin(s*4.86);
	return vec3(1.,.75,.34)*(.042+.28*beam*beam*beam)*wash;
}

vec3 downsample(vec2 p) {
	vec2 stepSize=0.82/vec2(textureSize(u_source,0));
	return 0.25*(texture(u_source,p+stepSize).rgb+texture(u_source,p-stepSize).rgb+
		texture(u_source,p+vec2(-stepSize.x,stepSize.y)).rgb+texture(u_source,p+vec2(stepSize.x,-stepSize.y)).rgb);
}

void main(){
	if (u_pass>=0) {
		vec3 c=downsample(uv);
		if(u_pass==1) c*=smoothstep(.50,.90,dot(c,vec3(.30,.58,.12)));
		frag=vec4(c,1.);
		return;
	}
	// Keep the miniatures crisp. Smooth high-contrast subpixel edges
	// before adding the light scattered by the marquee bulbs.
	if(u_pass==-2){
		vec2 px=vec2(.59)/vec2(textureSize(u_source,0));
		vec3 c=texture(u_source,uv).rgb;
		vec3 a=texture(u_source,uv+px).rgb;
		vec3 b=texture(u_source,uv-px).rgb;
		vec3 d=texture(u_source,uv+vec2(px.x,-px.y)).rgb;
		vec3 e=texture(u_source,uv+vec2(-px.x,px.y)).rgb;
		vec3 diff=abs(a-b)+abs(d-e);
		c=mix(c,(a+b+d+e)*.25,.44*smoothstep(.15,.55,length(diff)));
		c+=u_glow_strength*(.42*texture(u_glow,uv).rgb+.35*texture(u_halo,uv).rgb)*(1.-c*.5);
		frag=vec4(pow(clamp(c,0.,1.),vec3(2.2)),1.);
		return;
	}
	vec2 p=uv*2.-1.;
	float edge=dot(p,p);
	// Recover view depth from the OpenGL depth attachment. Keep the
	// combat plane crisp and soften the close foreground and distant sets.
	float z=texture(u_depth,uv).r;
	float depth=u_clip.x*u_clip.y/mix(u_clip.y,u_clip.x,z);
	float defocus=smoothstep(.18,.48,abs(1.-u_distance/depth));
	vec4 scene=texture(u_source,uv);
	// Refract only exposed tar. Both taps must still be inside the pool,
	// keeping sprites, shots and the shoreline sharp.
	if(u_world==0 && scene.a<.5){
		vec2 q=u_camera.xy+vec2(p.x,-p.y)*u_camera.zw;
		float shimmer=sin(q.y*13.+u_time*3.1+sin(q.x*4.-u_time));
		vec2 offset=vec2(shimmer,.47*cos(q.y*7.+u_time*2.7))*.024/u_camera.zw;
		vec4 displaced=texture(u_source,uv+offset);
		scene.rgb=mix(scene.rgb,displaced.rgb,(1.-displaced.a)*(1.-scene.a));
	}
	vec3 c=mix(scene.rgb,texture(u_soft,uv).rgb,defocus*.94);
	vec3 glow=texture(u_glow,uv).rgb*.18+texture(u_halo,uv).rgb*.32;
	c+=u_glow_strength*glow*(1.-c*.5);
	c=mix(c,vec3(dot(c,vec3(.30,.58,.12))),1.-u_saturation);
	if(u_world==2) {
		// The last pink of the sky at the far edge, indigo in the foreground.
		float dusk=smoothstep(-.4,1.3,p.y-.33*p.x);
		c+=mix(vec3(.008,.003,.032),vec3(.105,.036,.105),dusk)*(1.-c)*(1.-c);
	}else c+=haze(p)*(1.-c*.77);
	c+=vec3(.019,.011,.045)*(1.-c)*(1.-c);
	c=mix(c,vec3(1.,.075,.07),u_damage*edge*.46);
	frag=vec4(pow(clamp(c,0.,1.),vec3(2.2)),1.);
}
#endif
