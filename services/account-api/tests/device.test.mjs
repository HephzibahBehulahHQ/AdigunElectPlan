import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';

test('device saving requires a matching file after close and cancels across account changes', async () => {
    const source = await readFile(new URL('../../../openecraft/src/managed_entry/device.js', import.meta.url));
    const {saveDrawing, supportsPicker} = await import('data:text/javascript;base64,' + source.toString('base64'));
    let epoch = '1', bytes, closed, aborted;
    const drawing = JSON.stringify({title: 'Àwòrán', pages: [1,2]});
    const handle = {
        createWritable: async () => ({
            write: async data => { bytes = data; },
            close: async () => { closed = true; },
            abort: async () => { aborted = true; }
        }),
        getFile: async () => { assert.ok(closed); return new Blob([bytes]); }
    };
    globalThis.window = {};
    Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{getItem: () => epoch}});
    try {
        assert.equal(supportsPicker(),false);
        window.showSaveFilePicker = async opts => { assert.equal(opts.suggestedName,'Panel.oec'); return handle; };
        assert.equal(await saveDrawing('Panel',drawing),'saved');
        assert.equal(bytes,drawing);
        handle.getFile = async () => new Blob(['incomplete']);
        assert.equal(await saveDrawing('Panel',drawing),'failed');
        closed = false;
        handle.createWritable = async () => ({write:async () => { epoch='2'; }, abort:async () => { aborted=true; }});
        assert.equal(await saveDrawing('Panel',drawing),'cancelled');
        assert.ok(aborted);
        assert.equal(closed,false);
        window.showSaveFilePicker = async () => {throw new DOMException('Cancel','AbortError');};
        assert.equal(await saveDrawing('Panel',drawing),'cancelled');
    } finally {
        delete globalThis.window;
        delete globalThis.localStorage;
    }
});
