// For more comments about what's going on here, check out the `hello_world`
// example.
import('./pkg').then(wasm => {
  let renderer = wasm.init();

  document.getElementById('change-color').addEventListener('click', () => {
    const red = document.getElementById('red').value;
    const green = document.getElementById('green').value;
    const blue = document.getElementById('blue').value;

    wasm.change_color(renderer, red, green, blue);
  });
}).catch(console.error);
