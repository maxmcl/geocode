<template>
  <div class="h-screen relative">
    <div id="map" class="h-full z-[1]"></div>
  </div>
</template>

<script lang="ts">
import { defineComponent } from "vue";
import leaflet from "leaflet";
import { onMounted, ref, Ref } from "vue";

interface Coords {
  latitude: number;
  longitude: number;
}

export default defineComponent({
  name: "HomeView",
  components: {},
  setup() {
    let map: leaflet.Map;
    onMounted(() => {
      map = leaflet.map("map");
      leaflet
        .tileLayer(
          `https://api.mapbox.com/styles/v1/{id}/tiles/{z}/{x}/{y}?access_token=${process.env.VUE_APP_API_KEY}`,
          {
            attribution:
              'Map data &copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors, Imagery © <a href="https://www.mapbox.com/">Mapbox</a>',
            maxZoom: 18,
            id: "mapbox/streets-v11",
            tileSize: 512,
            zoomOffset: -1,
            accessToken: process.env.VUE_APP_API_KEY,
          }
        )
        .addTo(map);

      getGeolocation();
    });
    const coords: Ref<null | Coords> = ref(null);
    const fetchCoords: Ref<null | boolean> = ref(null);
    const geoMarker: Ref<null | leaflet.Marker> = ref(null);

    const getGeolocation = () => {
      fetchCoords.value = true;
      navigator.geolocation.getCurrentPosition(setCoords, getLocError);
    };
    // Hack to prevent the no-undef error
    /* global GeolocationPosition */
    const setCoords = (pos: GeolocationPosition) => {
      fetchCoords.value = null;
      coords.value = {
        latitude: pos.coords.latitude,
        longitude: pos.coords.longitude,
      };
      sessionStorage.setItem("coords", JSON.stringify(coords.value));
      plot(coords.value);
    };
    const plot = (coords: null | Coords) => {
      if (coords?.latitude && coords?.longitude) {
        geoMarker.value = leaflet
          .marker([coords.latitude, coords.longitude])
          .addTo(map);

        map.setView([coords.latitude, coords.longitude], 13);
      }
    };
    const getLocError = (err: unknown) => {
      console.log(err);
    };
    return { coords, geoMarker };
  },
});
</script>
