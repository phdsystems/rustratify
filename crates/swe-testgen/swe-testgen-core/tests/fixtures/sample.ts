// Sample TypeScript file for integration testing

export function add(a: number, b: number): number {
    return a + b;
}

export function subtract(a: number, b: number): number {
    return a - b;
}

export async function fetchData(url: string): Promise<string> {
    const response = await fetch(url);
    return response.text();
}

export class Calculator {
    private value: number = 0;

    constructor(initial: number = 0) {
        this.value = initial;
    }

    add(n: number): void {
        this.value += n;
    }

    subtract(n: number): void {
        this.value -= n;
    }

    getValue(): number {
        return this.value;
    }

    reset(): void {
        this.value = 0;
    }
}
