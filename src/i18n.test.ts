import test from 'node:test';
import assert from 'node:assert/strict';
import {translate} from './i18n.ts';

test('settings and capture share the selected interface language',()=>{
 assert.equal(translate('english','Uygula'),'Apply');
 assert.equal(translate('english','Kaydet'),'Save');
 assert.equal(translate('turkish','Kaydet'),'Kaydet');
 assert.equal(translate('english','OCR işlemi görüntüyü işleyemedi (kod: 2).'),'OCR could not process the image (code: 2).');
});
