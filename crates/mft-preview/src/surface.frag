
// Preview sunlight, hemisphere sky/ground fill, GGX highlights and ACES tone mapping in linear light.
uniform float seconds;
uniform vec3 cameraPosition;
in vec3 pos, nor, gamePoint;
in vec4 tintValue;
layout(location=0) out vec4 outColor;
vec3 aces(vec3 x){
    return clamp((x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14),vec3(0.),vec3(1.));
}
void main(){
    vec3 toEye = cameraPosition - pos;
    vec3 n = normalize(gl_FrontFacing ? nor : -nor);
    Surface s = mft_surface(gamePoint,n,tintValue,gamePoint+toEye,seconds);
    vec3 v = normalize(toEye);
    vec3 l = normalize(vec3(.6,1.,.4));
    vec3 h = normalize(l + v);
    float nl = max(dot(s.normal,l),0.);
    float nv = max(dot(s.normal,v),.001);
    float nh = max(dot(s.normal,h),0.);
    float a2 = pow(s.roughness,4.);
    float d = a2 / max(1e-8,3.141593*pow(nh*nh*(a2-1.)+1.,2.));
    float k = pow(s.roughness+1.,2.)*.125;
    float visibility = .25 / (mix(nl,1.,k)*mix(nv,1.,k));
    float f0 = .16*s.reflectance*s.reflectance;
    float f = mix(f0,1.,pow(1.-max(dot(v,h),0.),5.));
    float fresnel_env = mix(f0,1.,pow(1.-nv,5.))*(1.-s.roughness)*(1.-s.roughness);
    vec3 hemi = mix(vec3(.24,.21,.17),vec3(.46,.56,.74),.5+.5*s.normal.y);
    vec3 sky_spec = vec3(.42,.60,.86)*fresnel_env*.35;
    vec3 lit = s.emission + hemi*s.colour + sky_spec + vec3(2.55,2.28,1.82)*nl*
        (s.colour*(1.-f)/3.141593+f*d*visibility);
    vec3 mapped = aces(lit);
    outColor = vec4(mix(12.92*mapped,1.055*pow(max(mapped,vec3(0.)),vec3(1./2.4))-.055,
        step(vec3(.0031308),mapped)),1.);
}
