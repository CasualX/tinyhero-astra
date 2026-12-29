// A single upright print in tile units. Filter both paper and ink at
// screen resolution so diagonal edges stay clean as the camera moves.
float cardFrame(vec2 p,vec2 size,float r){
	vec2 d=abs(p)-size+r;
	return length(max(d,0.))+min(max(d.x,d.y),0.)-r;
}

float paperEdge(vec2 p){
	return cardFrame(p,vec2(1.205,1.765),.115);
}

float cardStroke(vec2 p,vec2 a,vec2 b){
	vec2 v=b-a;
	return length(p-a-v*clamp(dot(p-a,v)/dot(v,v),0.,1.));
}

float diamondPip(vec2 p){
	return dot(abs(p),vec2(.8,.6))-.194;
}

vec3 sevenOfDiamonds(vec3 ground,vec2 p){
	float edge=paperEdge(p);
	float aa=max(.001,.62*fwidth(edge));
	float shadow=paperEdge(p-vec2(.035,-.02));
	ground*=.56+.44*smoothstep(-.018-aa,.052+aa,shadow);

	// Two columns of three, with the offset seventh pip between them.
	vec2 q=abs(p);
	float ink=min(diamondPip(q-vec2(.57,1.10)),diamondPip(vec2(q.x-.57,p.y)));
	ink=min(ink,diamondPip(p-vec2(0.,.55)));

	// The opposite corner carries the same index upside down.
	vec2 index=(p.y<0.?p:-p)+vec2(.978,1.46);
	float seven=cardStroke(index,vec2(-.106,-.15),vec2(.106,-.15));
	seven=min(seven,cardStroke(index,vec2(.106,-.15),vec2(-.04,.15)));
	seven=min(seven,cardStroke(index,vec2(-.106,-.15),vec2(-.106,-.095)));
	ink=min(ink,seven-.029);
	ink=min(ink,.41*diamondPip((index-vec2(0.,.364))/.41));
	float filterWidth=max(.001,.62*fwidth(ink));

	vec3 paper=vec3(1.,.958,.871);
	// Printed pinline and the darker edge where the red ink pools.
	float pin=1.-smoothstep(.007-aa,.007+aa,abs(edge+.069));
	paper=mix(paper,vec3(.85,.51,.28),pin*.64);
	vec3 dye=mix(vec3(.74,.018,.036),vec3(.98,.024,.067),smoothstep(.0,.088,-ink));
	vec3 printColor=mix(paper,dye,1.-smoothstep(-filterWidth,filterWidth,ink));
	vec3 stock=mix(vec3(.63,.56,.52),printColor,1.-smoothstep(-aa,aa,edge+.024));
	return mix(ground,stock,1.-smoothstep(-aa,aa,edge));
}

// Deck artwork uses a single coordinate system measured in original print
// pixels. Draw the repeating motifs and indices anew at screen resolution.
float cardCoverage(float d){
	float aa=max(.01,.65*fwidth(d));
	return 1.-smoothstep(-aa,aa,d);
}

vec3 deckBack(vec2 p,bool red){
	vec3 paper=vec3(1.,.96,.89);
	vec3 ink=red?vec3(.86,.042,.098):vec3(.065,.19,.87);
	float rim=cardFrame(p,vec2(57.,25.),2.3);
	vec3 c=mix(paper,.78*ink,cardCoverage(rim));
	// Interlock two sets of chevrons. Fade to their average ink coverage
	// when the pattern gets smaller than a pair of screen pixels.
	vec2 q=p/vec2(8.,11.);
	float fold=abs(fract(q.y+.5)-.5);
	float band=abs(fract(q.x+.86*fold)-.5);
	float aa=clamp(.6*(fwidth(q.x)+.86*fwidth(q.y)),.005,.5);
	float line=1.-smoothstep(.15-aa,.15+aa,band);
	line=mix(line,.3,smoothstep(.18,.48,aa));
	float glint=(1.-smoothstep(.037-aa,.037+aa,abs(band-.36)))*(1.-smoothstep(.05,.25,aa));
	vec3 weave=mix(ink,paper,line+.37*glint);
	weave=mix(weave,.57*ink,cardCoverage(abs(rim+3.)-.96));
	c=mix(c,weave,cardCoverage(rim+2.));
	c=mix(c,paper,cardCoverage(abs(rim+1.7)-.46));
	return c;
}

// A tent filter spanning the source image, including the seams where the
// artwork crosses into another 32px atlas cell. Undo the painted shading
// per tap so each pigment is relit only by the actual scene lighting.
vec3 cardPortrait(vec2 p,ivec3 rows,int height){
	vec2 span=clamp(.65+.55*fwidth(p),vec2(1.),vec2(1.5));
	vec2 offset=fract(p)-.5;
	vec3 sum=vec3(0.);
	float total=0.;
	for(int j=-1;j<=1;j++){
		int y=int(floor(p.y))+j;
		float w=max(0.,1.-abs(float(j)-offset.y)/span.y);
		int row=height-y;
		float shade=row>38?12.:row>31?11.:row>22?10.:row>13?9.:8.;
		for(int i=-1;i<=1;i++){
			int x=int(floor(p.x))+i;
			float tap=w*max(0.,1.-abs(float(i)-offset.x)/span.x);
			int id=rows[y/32]+x/32;
			ivec2 cell=ivec2(id%64,id/64)*32;
			sum+=texelFetch(u_tiles,cell+ivec2(x%32,y%32),0).rgb*(tap*12./shade);
			total+=tap;
		}
	}
	return sum*vec3(1.32,1.26,1.17)/total;
}

float heartPip(vec2 p){
	p.x=abs(p.x);
	float lobes=length(p-vec2(.45,-.30))-.51;
	float point=dot(p,vec2(.756,.655))-.655;
	return mix(lobes,point,smoothstep(-.12,.18,p.y));
}

vec3 queenOfHearts(vec2 p,vec3 portrait){
	vec3 paper=vec3(1.,.965,.88);
	vec3 red=vec3(.91,.018,.062);
	float frame=cardFrame(p,vec2(52.5,21.5),1.5);
	vec3 navy=vec3(.085,.04,.12);
	// Rotate the mirrored indices so each crown faces its own Q.
	vec2 q=vec2(-p.y,p.x)*(p.x<0.?1.:-1.);
	vec2 index=q-vec2(26.,-49.);
	float letter=abs(length(index*vec2(1.32,.68))-2.75)-.83;
	letter=min(letter,cardStroke(index,vec2(.4,1.55),vec2(2.6,4.35))-.73);
	float pip=3.1*heartPip((q-vec2(26.,-38.))/3.1);
	// Re-ink the triangular suit panel up to the edge of the portrait.
	float field=max(6.6-q.x,dot(q,vec2(-.76,.65))+30.);
	vec3 c=mix(portrait,paper,cardCoverage(field));
	c=mix(c,red,cardCoverage(heartPip((q-vec2(14.,-43.))/6.)));
	c=mix(paper,c,cardCoverage(frame));
	c=mix(c,navy,cardCoverage(abs(frame)-.58));
	return mix(c,red,cardCoverage(min(pip,letter)));
}

vec3 deckFace(vec2 uv,int face,vec3 rowImages){
	// Trim two outer pixels of paper so all taps stay inside the print.
	int height=face==195?96:64;
	vec2 size=face==195?vec2(96.):vec2(128.,64.);
	vec2 p=mix(vec2(2.),size-2.,uv);
	vec2 center=p-.5*size;
	if(face==12 || face==16) return deckBack(center,face==16);
	vec3 art=cardPortrait(p,ivec3(rowImages+.5),height);
	return face==72?queenOfHearts(center,art):art;
}
