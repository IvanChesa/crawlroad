import { Component, ElementRef, afterNextRender, output, viewChild } from '@angular/core';

/**
 * A dialog with a question. It opens when it is drawn, and says which button closed it: the value of
 * that button, or nothing if it was the Escape key. Its heading is the element `ask-h`.
 */
@Component({
  selector: 'app-ask',
  template: `
    <dialog #dialog class="ask" aria-labelledby="ask-h" (close)="answered.emit(dialog.returnValue)">
      <form method="dialog"><ng-content /></form>
    </dialog>
  `,
})
export class Ask {
  readonly answered = output<string>();
  private readonly dialog = viewChild.required<ElementRef<HTMLDialogElement>>('dialog');

  constructor() {
    afterNextRender(() => this.dialog().nativeElement.showModal());
  }
}
