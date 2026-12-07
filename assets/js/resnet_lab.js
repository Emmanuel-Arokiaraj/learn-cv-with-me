(() => {
  const samples = {
    cat: {
      url: "https://images.unsplash.com/photo-1514888286974-6c03e2ca1dba?auto=format&fit=crop&w=640&q=75",
      alt: "Tabby cat portrait",
    },
    dog: {
      url: "https://images.unsplash.com/photo-1543466835-00a7907e9de1?auto=format&fit=crop&w=640&q=75",
      alt: "Dog portrait",
    },
    bird: {
      url: "https://images.unsplash.com/photo-1444464666168-49d633b86797?auto=format&fit=crop&w=640&q=75",
      alt: "Kingfisher perched on a branch",
    },
  };

  function init() {
    const root = document.getElementById("resnet-lab");
    if (!root || root.dataset.bound === "true") return;
    const ids = ["resnet-upload", "resnet-block-size", "resnet-strength", "resnet-lab-status"];
    if (ids.some((id) => !root.querySelector(`#${id}`))) return;
    const canvases = ["original", "baseline", "residual", "rebuilt"].map((name) => {
      const canvas = root.querySelector(`#resnet-${name}`);
      return canvas ? { name, canvas, ctx: canvas.getContext("2d", { willReadFrequently: true }) } : null;
    });
    if (canvases.some((item) => !item?.ctx)) return;

    const upload = root.querySelector("#resnet-upload");
    const blockInput = root.querySelector("#resnet-block-size");
    const strengthInput = root.querySelector("#resnet-strength");
    const status = root.querySelector("#resnet-lab-status");
    const readout = root.querySelector("#resnet-pixel-readout");
    let originalPixels = null;
    let baselinePixels = null;
    let residualPixels = null;
    let imageUrl = null;
    let serial = 0;

    function announce(message, isError = false) {
      status.textContent = message;
      status.dataset.state = isError ? "error" : "ready";
    }

    function drawBase(image) {
      const canvas = canvases[0].canvas;
      const { width, height } = canvas;
      const sourceRatio = image.width / image.height;
      const targetRatio = width / height;
      let sx = 0, sy = 0, sw = image.width, sh = image.height;
      if (sourceRatio > targetRatio) {
        sw = image.height * targetRatio;
        sx = (image.width - sw) / 2;
      } else {
        sh = image.width / targetRatio;
        sy = (image.height - sh) / 2;
      }
      canvases[0].ctx.clearRect(0, 0, width, height);
      canvases[0].ctx.drawImage(image, sx, sy, sw, sh, 0, 0, width, height);
      originalPixels = canvases[0].ctx.getImageData(0, 0, width, height);
      render();
    }

    function load(url, label) {
      const request = ++serial;
      announce(`Loading ${label} photo…`);
      const image = new Image();
      image.crossOrigin = "anonymous";
      image.onload = () => {
        if (request !== serial || !root.isConnected) return;
        try {
          drawBase(image);
          announce(`${label} loaded. Click any panel to inspect a pixel.`);
        } catch (error) {
          announce("Browser could not read this photo for pixel math. Try another sample or upload an image.", true);
        }
      };
      image.onerror = () => {
        if (request === serial && root.isConnected) announce(`Could not load ${label} photo. Check internet or upload an image.`, true);
      };
      image.src = url;
    }

    function render() {
      if (!originalPixels) return;
      const width = originalPixels.width;
      const height = originalPixels.height;
      const block = Math.max(2, Number(blockInput.value) || 8);
      const strength = (Number(strengthInput.value) || 0) / 100;
      const small = document.createElement("canvas");
      small.width = Math.max(1, Math.round(width / block));
      small.height = Math.max(1, Math.round(height / block));
      const smallCtx = small.getContext("2d", { willReadFrequently: true });
      smallCtx.imageSmoothingEnabled = true;
      smallCtx.drawImage(canvases[0].canvas, 0, 0, small.width, small.height);
      const baselineCanvas = document.createElement("canvas");
      baselineCanvas.width = width;
      baselineCanvas.height = height;
      const baselineCtx = baselineCanvas.getContext("2d", { willReadFrequently: true });
      baselineCtx.imageSmoothingEnabled = true;
      baselineCtx.drawImage(small, 0, 0, width, height);
      baselinePixels = baselineCtx.getImageData(0, 0, width, height);
      canvases[1].ctx.putImageData(baselinePixels, 0, 0);

      const residualImage = canvases[2].ctx.createImageData(width, height);
      const rebuiltImage = canvases[3].ctx.createImageData(width, height);
      residualPixels = new Int16Array(width * height * 4);
      for (let index = 0; index < originalPixels.data.length; index += 4) {
        for (let channel = 0; channel < 3; channel += 1) {
          const delta = originalPixels.data[index + channel] - baselinePixels.data[index + channel];
          residualPixels[index + channel] = delta;
          residualImage.data[index + channel] = Math.max(0, Math.min(255, 128 + delta * 2));
          rebuiltImage.data[index + channel] = Math.max(0, Math.min(255, baselinePixels.data[index + channel] + delta * strength));
        }
        residualPixels[index + 3] = 255;
        residualImage.data[index + 3] = 255;
        rebuiltImage.data[index + 3] = 255;
      }
      canvases[2].ctx.putImageData(residualImage, 0, 0);
      canvases[3].ctx.putImageData(rebuiltImage, 0, 0);
      root.querySelector("#resnet-block-value").textContent = `${block} px`;
      root.querySelector("#resnet-strength-value").textContent = `${Math.round(strength * 100)}%`;
      if (readout.dataset.selected !== "true") {
        readout.textContent = `Per pixel: target = baseline + residual. At ${Math.round(strength * 100)}% strength, output uses ${strength.toFixed(2)} × correction.`;
      }
    }

    root.querySelectorAll("[data-resnet-sample]").forEach((button) => {
      button.addEventListener("click", () => {
        root.querySelectorAll("[data-resnet-sample]").forEach((item) => item.classList.toggle("selected", item === button));
        if (imageUrl) URL.revokeObjectURL(imageUrl);
        load(button.dataset.imageUrl || samples[button.dataset.resnetSample]?.url, button.dataset.resnetSample || "sample");
      });
    });
    upload.addEventListener("change", () => {
      const file = upload.files?.[0];
      if (!file) return;
      if (!file.type.startsWith("image/")) {
        announce("Choose an image file.", true);
        return;
      }
      if (imageUrl) URL.revokeObjectURL(imageUrl);
      imageUrl = URL.createObjectURL(file);
      root.querySelectorAll("[data-resnet-sample]").forEach((item) => item.classList.remove("selected"));
      load(imageUrl, file.name);
    });
    blockInput.addEventListener("input", render);
    strengthInput.addEventListener("input", render);
    canvases.forEach(({ canvas, name }) => canvas.addEventListener("click", (event) => {
      if (!originalPixels || !baselinePixels || !residualPixels) return;
      const rect = canvas.getBoundingClientRect();
      const x = Math.min(canvas.width - 1, Math.max(0, Math.floor((event.clientX - rect.left) * canvas.width / rect.width)));
      const y = Math.min(canvas.height - 1, Math.max(0, Math.floor((event.clientY - rect.top) * canvas.height / rect.height)));
      const index = (y * canvas.width + x) * 4;
      const rgb = (data, offset) => `${data[offset]}, ${data[offset + 1]}, ${data[offset + 2]}`;
      readout.dataset.selected = "true";
      readout.textContent = `Pixel (${x}, ${y}) · Target [${rgb(originalPixels.data, index)}] = Baseline [${rgb(baselinePixels.data, index)}] + Residual [${residualPixels[index]}, ${residualPixels[index + 1]}, ${residualPixels[index + 2]}]. Selected panel: ${name}.`;
    }));
    root.dataset.bound = "true";
    const first = root.querySelector('[data-resnet-sample="cat"]');
    load(first?.dataset.imageUrl || samples.cat.url, "cat");
  }

  window.initResnetLab = init;
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init, { once: true });
  else init();
})();
