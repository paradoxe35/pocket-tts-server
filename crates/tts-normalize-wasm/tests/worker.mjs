// A worker thread that loads the package and normalizes one text, for normalize.test.mjs.
import { parentPort, workerData } from "node:worker_threads";

const { init } = await import(workerData.loader);
const normalizer = await init();
parentPort.postMessage(normalizer.normalize(workerData.text, workerData.language));
