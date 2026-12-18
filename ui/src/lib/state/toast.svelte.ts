class ToastState {
  message = $state('');
  #timer: ReturnType<typeof setTimeout> | undefined;
  show(msg: string, ms = 4500) {
    this.message = msg;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => (this.message = ''), ms);
  }
}
export const toast = new ToastState();
