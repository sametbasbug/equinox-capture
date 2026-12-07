import {strict as assert} from 'node:assert';
import {test} from 'node:test';
import {recordShortcut, keysForDisplay, grabsTypingKey} from './shortcut.ts';

const key = (code:string) => ({code,ctrlKey:false,altKey:false,metaKey:false,shiftKey:false});

test('Numpad 5 is captured without modifiers and differs from the number row',()=>{
 assert.equal(recordShortcut(key('Numpad5')),'Numpad5');
 assert.equal(recordShortcut(key('Digit5')),'Digit5');
 assert.deepEqual(keysForDisplay('Numpad5',false),['Numpad 5']);
 assert.equal(grabsTypingKey('Numpad5'),false);
});

test('standalone special keys and arbitrary chords are accepted',()=>{
 assert.equal(recordShortcut(key('PrintScreen')),'PrintScreen');
 assert.equal(recordShortcut({...key('F8'),altKey:true}),'Alt+F8');
 assert.equal(recordShortcut({...key('KeyQ'),metaKey:true,shiftKey:true}),'Shift+Super+KeyQ');
 assert.equal(recordShortcut({...key('ControlLeft'),ctrlKey:true}),null);
 assert.equal(recordShortcut(key('Escape')),null);
 assert.equal(grabsTypingKey('KeyA'),true);
 assert.deepEqual(keysForDisplay('CommandOrControl+Shift+2',true),['⌘','⇧','2']);
});
