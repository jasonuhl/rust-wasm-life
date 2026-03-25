import init from "./life/pkg/life.js";

const runWasm = async () => {
  const lifeWasm = await init("./life/pkg/life_bg.wasm");

  const lifeCanvasElement = document.getElementById("lifeCanvas");
  const lifeCanvasContext = lifeCanvasElement.getContext("2d");
  const lifeCanvasImageData = lifeCanvasContext.createImageData(
    lifeCanvasElement.width,
    lifeCanvasElement.height
  );

  const drawLife = () => {
    const lifeWidth = 50;
    const lifeHeight = 37;

    const outputPointer = lifeWasm.get_life_buffer_pointer();
    let wasmMemory = new Uint8Array(lifeWasm.memory.buffer);
    const imageDataArray = wasmMemory.slice(
      outputPointer,
      outputPointer + lifeWidth * lifeHeight * 4
    );

    lifeCanvasImageData.data.set(imageDataArray);
    lifeCanvasContext.clearRect(0, 0, lifeCanvasElement.width, lifeCanvasElement.height);
    lifeCanvasContext.putImageData(lifeCanvasImageData, 0, 0);
  };

  lifeWasm.init_life();
  drawLife();
  setInterval(() => {
    lifeWasm.generate_life();
    drawLife();
  }, 250);
};
runWasm();
