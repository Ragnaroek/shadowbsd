let memory;
const decoder = new TextDecoder();

export function setMemory(m) {
  memory = m;
}

export const env = {
  js_console_log(ptr, len) {
    const bytes = new Uint8Array(memory.buffer, ptr >>> 0, len >>> 0);
    console.log(decoder.decode(bytes));
  },
};
