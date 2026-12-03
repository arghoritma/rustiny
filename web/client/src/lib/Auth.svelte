<script lang="ts">
  export let title: string;
  export let action: string;
  export let register = false;
  export let link = "";
  export let linkText = "";
  export let submit: (event: SubmitEvent, endpoint: string) => Promise<void>;
</script>

<section class="auth">
  <p class="eyebrow">ACCOUNT</p>
  <h1>{title}</h1>
  <form on:submit={(event) => submit(event, action)}>
    {#if register}<input name="name" placeholder="Name (optional)" />{/if}
    <input name="email" type="email" placeholder="Email" required />
    <input name="password" type="password" placeholder="Password" required />
    <button>{register ? "Create account" : "Continue"}</button>
  </form>
  {#if link}<a href={link}>{linkText}</a>{/if}
</section>
