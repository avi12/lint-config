export const CASES = [
  {
    name: "mutations of options props are reported",
    filename: "Case.vue",
    code: `<template>
  <input v-model="todo.type" />
  <button @click="count++">{{ count }}</button>
  <input v-model="items" />
</template>
<script>
export default {
  props: ["todo", "count", "items"],
  methods: {
    update() {
      this.todo.name = "x";
      this.items.push(1);
      delete this.todo.done;
    }
  },
  setup(props) {
    props.count = 1;
    props.items.sort();
  }
};
</script>
`
  },
  {
    name: "mutations of script setup props are reported",
    filename: "Case.vue",
    code: `<template>
  <input v-model="props.value" />
  <button @click="value = 1" />
</template>
<script setup lang="ts">
const props = defineProps<{ value: string; list: string[] }>();
props.list.push("a");
Object.assign(props.list, []);
</script>
`
  },
  {
    name: "destructured setup props are reported",
    filename: "Case.vue",
    code: `<script setup>
const { list, nested: { deep } } = defineProps(["list", "nested"]);
list.push(1);
deep.x = 1;
</script>
`
  },
  {
    name: "shallowOnly reports only direct assignments",
    filename: "Case.vue",
    code: `<template>
  <input v-model="todo.type" />
  <input v-model="todo" />
</template>
<script>
export default {
  props: ["todo"],
  methods: {
    update() {
      this.todo.name = "x";
      this.todo = {};
    }
  }
};
</script>
`,
    options: [{ shallowOnly: true }]
  },
  {
    name: "reading props and binding them is allowed",
    filename: "Case.vue",
    code: `<template>
  <MyComponent :value="todo.type" />
  <input :value="count" />
</template>
<script>
export default {
  props: ["todo", "count"],
  data() {
    return { local: this.count };
  }
};
</script>
`
  }
];
