use leptos::prelude::*;

pub fn cards(label: &'static str, layout: &'static str, count: usize, image: bool) -> impl IntoView {
    view! {
        <div role="status" class=layout>
            <span class="sr-only">{label}</span>
            {(0..count).map(|_| view! {
                <div aria-hidden="true" class="min-w-0 space-y-4 rounded-2xl bg-surface-700 p-5 shadow-sm motion-safe:animate-pulse">
                    {image.then(|| view! { <div class="h-36 rounded-xl bg-surface-800"></div> })}
                    <div class="h-5 w-1/3 rounded bg-surface-800"></div>
                    <div class="h-6 w-5/6 rounded bg-surface-800"></div>
                    <div class="h-4 w-2/3 rounded bg-surface-800"></div>
                    <div class="h-4 rounded bg-surface-800"></div>
                    <div class="h-11 w-1/2 rounded-lg bg-surface-800"></div>
                </div>
            }).collect_view()}
        </div>
    }
}

pub fn row(label: &'static str, image: bool) -> impl IntoView {
    cards(label, "grid w-full shrink-0 auto-cols-[min(100%,19rem)] grid-flow-col gap-4 overflow-hidden sm:gap-5", 4, image)
}

pub fn progress() -> impl IntoView {
    view! {
        <div role="status" class="w-full space-y-3 motion-safe:animate-pulse">
            <span class="sr-only">"Loading course progress"</span>
            <div class="h-4 w-2/3 rounded bg-foreground-400/20"></div>
            <div class="h-11 w-full rounded-xl bg-foreground-400/20"></div>
        </div>
    }
}

pub fn prayers() -> impl IntoView {
    view! {
        <div role="status" class="space-y-8 motion-safe:animate-pulse">
            <span class="sr-only">"Loading prayer times"</span>
            <div class="flex min-h-44 flex-wrap items-center justify-between gap-5 rounded-2xl bg-surface-700 p-6">
                <div class="w-48 space-y-4">
                    <div class="h-4 w-2/3 rounded bg-surface-800"></div>
                    <div class="h-8 rounded bg-surface-800"></div>
                </div>
                <div class="h-20 w-64 max-w-full rounded-xl bg-surface-800"></div>
            </div>
            <div class="grid grid-cols-2 gap-3 sm:grid-cols-3 sm:gap-4 lg:grid-cols-6">
                {(0..6).map(|_| view! {
                    <div class="space-y-3 rounded-xl bg-surface-700 p-4">
                        <div class="h-4 w-2/3 rounded bg-surface-800"></div>
                        <div class="h-6 rounded bg-surface-800"></div>
                        <div class="h-3 w-3/4 rounded bg-surface-800"></div>
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}
