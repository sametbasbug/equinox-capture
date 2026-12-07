import {restoreSelection} from './selection.ts';
import test from 'node:test';
import assert from 'node:assert/strict';
import {pixelBounds,rect,screenPoint} from './selection.ts';
test('dragging backwards is equivalent',()=>{
  assert.deepEqual(rect({x:30,y:41},{x:5,y:10}),{x:5,y:10,w:25,h:31});
});
test('fractional DPI and screen origin are mapped to physical pixels',()=>{
  assert.deepEqual(screenPoint({x:0,y:150},{x:-400,y:0,w:800,h:400},{w:1000,h:500}),{x:500,y:187.5});
  assert.deepEqual(pixelBounds({x:10.25,y:11.8,w:4.5,h:10.3},100,100),{x:10,y:11,w:5,h:12});
});
test('crop stays inside the real frame at both edges',()=>{
  assert.deepEqual(pixelBounds({x:-3,y:18.3,w:106,h:4},100,20),{x:0,y:18,w:100,h:2});
});


test('raw frames require exactly four bytes per pixel and bounded dimensions', async () => {
 const {validRgbaFrame}=await import('./selection.ts');
 assert.equal(validRgbaFrame(3840,2160,3840*2160*4),true);
 assert.equal(validRgbaFrame(10,10,399),false);
 assert.equal(validRgbaFrame(0,1080,0),false);
 assert.equal(validRgbaFrame(17000,2,136000),false);
 assert.equal(validRgbaFrame(10000,10000,400000000),false);
});

test('remembered area requires the same display layout, pixel size and valid bounds',()=>{
 const data={key:'display-a:layout-1',width:1920,height:1080,area:{x:130,y:50,w:400,h:200}};
 assert.deepEqual(restoreSelection(data,data.key,1920,1080),data.area);
 assert.equal(restoreSelection(data,'display-a:layout-2',1920,1080),null);
 assert.equal(restoreSelection(data,data.key,2560,1440),null);
 assert.equal(restoreSelection({...data,area:{...data.area,x:1900}},data.key,1920,1080),null);
});
