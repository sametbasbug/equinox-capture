export type ShortcutEvent = Pick<KeyboardEvent, 'code'|'altKey'|'ctrlKey'|'metaKey'|'shiftKey'>;

const additionalKeys = new Set(['PrintScreen','Pause','Insert','Delete','Home','End','PageUp','PageDown',
 'ArrowUp','ArrowDown','ArrowLeft','ArrowRight','Space','Enter','Backspace','Backquote','Minus','Equal',
 'BracketLeft','BracketRight','Backslash','Semicolon','Quote','Comma','Period','Slash',
 'NumpadAdd','NumpadSubtract','NumpadMultiply','NumpadDivide','NumpadDecimal','NumpadEnter','NumpadEqual']);

export function recordShortcut(e: ShortcutEvent) {
 if (!/^(Key[A-Z]|Digit[0-9]|Numpad[0-9]|F([1-9]|1\d|2[0-4]))$/.test(e.code) && !additionalKeys.has(e.code)) return null;
 return [e.ctrlKey?'Control':'', e.altKey?'Alt':'', e.shiftKey?'Shift':'', e.metaKey?'Super':'',e.code].filter(Boolean).join('+');
}

export function keysForDisplay(shortcut: string, mac: boolean) {
 const labels: Record<string,string> = {
  CommandOrControl:mac?'⌘':'Ctrl',Control:mac?'⌃':'Ctrl',Shift:mac?'⇧':'Shift',
  Alt:mac?'⌥':'Alt',Super:mac?'⌘':'Win',PrintScreen:'Print Screen',Space:'Boşluk',
  NumpadAdd:'Numpad +',NumpadSubtract:'Numpad −',NumpadMultiply:'Numpad ×',
  NumpadDivide:'Numpad ÷',NumpadDecimal:'Numpad .',NumpadEnter:'Numpad Enter',
 };
 return shortcut.split('+').map(key=>labels[key] ?? key.replace(/^Key([A-Z])$/,'$1').replace(/^Digit([0-9])$/,'$1').replace(/^Numpad(\d)$/,'Numpad $1'));
}

export function grabsTypingKey(shortcut: string) {
 return /^(Key[A-Z]|Digit[0-9]|Space|Enter|Backspace|Quote|Comma|Period|Semicolon|Slash|Minus|Equal|Backquote|Backslash|BracketLeft|BracketRight)$/.test(shortcut);
}
