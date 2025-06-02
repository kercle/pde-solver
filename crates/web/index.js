// For more comments about what's going on here, check out the `hello_world`
// example.
import('./pkg').then(wasm => {
  let canvas = document.getElementById('canvas');
  canvas.width = window.innerWidth;

  let renderer = wasm.init();
  let scene = wasm.init_scene(canvas.clientWidth, canvas.clientHeight);

  wasm.draw_scene(renderer, scene);

  window.addEventListener('resize', () => {
    canvas.width = window.innerWidth;
    canvas.height = 800; // Fixed height for simplicity

    console.log(`Resizing canvas to ${canvas.width}x${canvas.height}`);

    wasm.resize_viewport(renderer, scene, canvas.width, canvas.height);
  });

  document.getElementById('change-color').addEventListener('click', () => {
    scene.red = document.getElementById('red').value / 255.0;
    scene.green = document.getElementById('green').value / 255.0;
    scene.blue = document.getElementById('blue').value / 255.0;

    wasm.draw_scene(renderer, scene);
  });

  document.getElementById('reset-view').addEventListener('click', () => {
    wasm.reset_view(renderer, scene);
  });


  let isDragging = false;
  let lastX = 0;
  let lastY = 0;

  canvas.addEventListener('wheel', (event) => {
    event.preventDefault();

    if (Math.abs(event.deltaY) < 0.01) return;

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
