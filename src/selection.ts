export type Point = { x: number; y: number };
export type Rect = Point & { w: number; h: number };
export function rect(a: Point, b: Point): Rect {
  return { x: Math.min(a.x,b.x), y: Math.min(a.y,b.y), w: Math.abs(a.x-b.x), h: Math.abs(a.y-b.y) };
}
export function clamp(value: number, min: number, max: number) {
  return Math.min(Math.max(value, min), Math.max(min,max));
}
export function screenPoint(client: Point, view: Rect, pixels: {w:number;h:number}): Point {
  return {x:clamp((client.x-view.x)*pixels.w/view.w,0,pixels.w),
          y:clamp((client.y-view.y)*pixels.h/view.h,0,pixels.h)};
}
export function pixelBounds(r: Rect, width: number, height: number): Rect {
  const x = clamp(Math.floor(r.x),0,width), y = clamp(Math.floor(r.y),0,height);
  return { x,y,w:clamp(Math.ceil(r.x+r.w),x,width)-x,h:clamp(Math.ceil(r.y+r.h),y,height)-y };
}
export function contains(r:Rect,p:Point) {return p.x>=r.x&&p.y>=r.y&&p.x<=r.x+r.w&&p.y<=r.y+r.h;}

export function validRgbaFrame(width:number,height:number,byteLength:number) {
 return Number.isInteger(width) && Number.isInteger(height) && width>0 && height>0
  && width<=16384 && height<=16384 && width*height<=64_000_000 && byteLength===width*height*4;
}

export function restoreSelection(value:unknown,key:string,width:number,height:number):Rect|null {
 if(!value||typeof value!=='object')return null;
 const stored=value as {key?:unknown;width?:unknown;height?:unknown;area?:Partial<Rect>};
 if(stored.key!==key||stored.width!==width||stored.height!==height||!stored.area)return null;
 const {x,y,w,h}=stored.area;
 if(typeof x!=='number'||typeof y!=='number'||typeof w!=='number'||typeof h!=='number'||
    ![x,y,w,h].every(Number.isInteger)||x<0||y<0||w<5||h<5||x+w>width||y+h>height)return null;
 return {x,y,w,h};
}
