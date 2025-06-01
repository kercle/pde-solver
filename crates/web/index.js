// For more comments about what's going on here, check out the `hello_world`
// example.
import('./pkg').then(wasm => {
  let renderer = wasm.init();
  let scene = wasm.init_scene();

  wasm.draw_scene(renderer, scene);

  document.getElementById('change-color').addEventListener('click', () => {
    scene.red = document.getElementById('red').value / 255.0;
    scene.green = document.getElementById('green').value / 255.0;
    scene.blue = document.getElementById('blue').value / 255.0;

    wasm.draw_scene(renderer, scene);
  });

  let canvas = document.getElementById('canvas');
  let isDragging = false;
  let lastX = 0;
  let lastY = 0;

  canvas.addEventListener('wheel', (event) => {
    event.preventDefault();

    const delta = event.deltaY / Math.abs(event.deltaY);

    wasm.zoom_canvas(renderer, scene, delta * 0.2);
  });

  canvas.addEventListener('mousedown', (event) => {
    isDragging = true;
    lastX = event.clientX;
    lastY = event.clientY;
  });

  canvas.addEventListener('mousemove', (event) => {
    if (!isDragging) return;

    const deltaX = event.clientX - lastX;
    const deltaY = event.clientY - lastY;

    wasm.rotate_camera(renderer, scene, 0.01 * deltaX, 0.01 * deltaY);

    lastX = event.clientX;
    lastY = event.clientY;
  });

  canvas.addEventListener('mouseup', () => {
    isDragging = false;
  });

  // Optional: handle mouse leaving the canvas
  canvas.addEventListener('mouseleave', () => {
    isDragging = false;
  });
}).catch(console.error);
