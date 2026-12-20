// A download event alone cannot establish that the OS persisted a file.
export function supportsPicker() {
    return typeof window.showSaveFilePicker === "function";
}

export async function saveDrawing(name, drawing) {
    const key = "adigunelectplan.workspace.generation";
    const original = localStorage.getItem(key);
    let stream;
    try {
        const handle = await window.showSaveFilePicker({
            suggestedName: name + ".oec",
            types: [{description: "AdigunElectPlan", accept: {"application/json": [".oec"]}}]
        });
        if (original !== localStorage.getItem(key)) return "cancelled";
        stream = await handle.createWritable();
        await stream.write(drawing);
        if (original !== localStorage.getItem(key)) {
            await stream.abort();
            return "cancelled";
        }
        await stream.close();
        stream = undefined;
        return await (await handle.getFile()).text() === drawing ? "saved" : "failed";
    } catch (error) {
        if (stream) await stream.abort().catch(() => {});
        return error.name === "AbortError" ? "cancelled" : "failed";
    }
}
