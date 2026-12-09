use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer
            id="start"
            class="overflow-hidden bg-[#120e38] px-6 pt-[clamp(30px,6vw,70px)] pb-[clamp(26px,4vw,48px)] text-[#f7f1df]"
        >
            <p class="mb-[clamp(10px,1.6vw,18px)] text-[clamp(12px,1.4vw,17px)] font-bold tracking-[0.22em] text-[#f0bd25] uppercase">
                "Let's grow"
            </p>
            <p class="text-[clamp(52px,14vw,200px)] leading-[0.86] font-extrabold tracking-[-0.045em]">
                "Together."
            </p>
            <a
                href="/register"
                class="mt-[clamp(18px,2.6vw,30px)] inline-block text-[13px] font-semibold tracking-[0.18em] text-[#f7f1df] uppercase underline decoration-[#f0bd25] decoration-2 underline-offset-8 hover:text-white"
            >
                "Register now"
            </a>
        </footer>
    }
}
