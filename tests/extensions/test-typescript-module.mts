import { answer } from "./test-typescript-import.ts";
const text: string = `module says ${answer as number}`;
document.getElementById("result")!.textContent = text;
